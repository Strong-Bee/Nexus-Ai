//! Tests for the GGUF parser and model discovery helpers.
//!
//! Builds a minimal valid GGUF file in a temp dir and verifies metadata parsing.

use std::io::Write;
use std::path::PathBuf;

use nexus_ai_lib::inference::gguf::{file_type_label, find_gguf_files, read_gguf_metadata};

/// Append a GGUF string (u64 length + utf8 bytes).
fn push_string(buf: &mut Vec<u8>, s: &str) {
    buf.extend_from_slice(&(s.len() as u64).to_le_bytes());
    buf.extend_from_slice(s.as_bytes());
}

fn push_u32(buf: &mut Vec<u8>, v: u32) {
    buf.extend_from_slice(&v.to_le_bytes());
}

fn push_u64(buf: &mut Vec<u8>, v: u64) {
    buf.extend_from_slice(&v.to_le_bytes());
}

/// Build a minimal GGUF v3 file with the given metadata KVs.
fn build_gguf() -> Vec<u8> {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"GGUF");
    push_u32(&mut buf, 3); // version
    push_u64(&mut buf, 0); // tensor count
    push_u64(&mut buf, 4); // metadata KV count

    // KV 1: general.architecture = "llama"
    push_string(&mut buf, "general.architecture");
    push_u32(&mut buf, 8); // TYPE_STRING
    push_string(&mut buf, "llama");

    // KV 2: general.name = "Test-Model-1.5B"
    push_string(&mut buf, "general.name");
    push_u32(&mut buf, 8);
    push_string(&mut buf, "Test-Model-1.5B");

    // KV 3: llama.context_length = 4096 (u32)
    push_string(&mut buf, "llama.context_length");
    push_u32(&mut buf, 4); // TYPE_UINT32
    push_u32(&mut buf, 4096);

    // KV 4: general.file_type = 13 (Q4_K_M) (u32)
    push_string(&mut buf, "general.file_type");
    push_u32(&mut buf, 4);
    push_u32(&mut buf, 13);

    buf
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("nexus-ai-gguf-tests").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn parses_valid_gguf_metadata() {
    let dir = temp_dir("valid");
    let path = dir.join("test-model.gguf");
    let mut f = std::fs::File::create(&path).unwrap();
    f.write_all(&build_gguf()).unwrap();
    f.flush().unwrap();

    let meta = read_gguf_metadata(&path).expect("should parse");
    assert_eq!(meta.architecture.as_deref(), Some("llama"));
    assert_eq!(meta.context_length, Some(4096));
    assert_eq!(meta.file_type, Some(13));
    assert_eq!(meta.quantization.as_deref(), Some("Q4_K_M"));
    assert_eq!(meta.name.as_deref(), Some("Test-Model-1.5B"));
    assert_eq!(meta.size_bytes, build_gguf().len() as u64);
}

#[test]
fn rejects_non_gguf_file() {
    let dir = temp_dir("invalid");
    let path = dir.join("not-a-model.gguf");
    std::fs::write(&path, b"this is not a gguf file").unwrap();

    let err = read_gguf_metadata(&path).unwrap_err();
    assert!(err.to_string().contains("GGUF") || err.to_string().contains("magic"));
}

#[test]
fn file_type_labels_cover_common_quantizations() {
    assert_eq!(file_type_label(0), "F32");
    assert_eq!(file_type_label(1), "F16");
    assert_eq!(file_type_label(13), "Q4_K_M");
    assert_eq!(file_type_label(15), "Q5_K_M");
    assert_eq!(file_type_label(999), "FT_999");
}

#[test]
fn find_gguf_files_discovers_nested_models() {
    let dir = temp_dir("discovery");
    let nested = dir.join("sub");
    std::fs::create_dir_all(&nested).unwrap();

    let gguf_a = dir.join("a.gguf");
    let gguf_b = nested.join("b.GGUF"); // case-insensitive extension
    std::fs::write(&gguf_a, build_gguf()).unwrap();
    std::fs::write(&gguf_b, build_gguf()).unwrap();
    std::fs::write(dir.join("readme.txt"), b"ignore me").unwrap();

    let found = find_gguf_files(&dir, 4);
    assert_eq!(found.len(), 2, "expected exactly the two gguf files");
}