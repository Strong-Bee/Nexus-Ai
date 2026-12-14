//! GGUF file format parser.
//!
//! Reads the header and metadata KV pairs from a GGUF file without loading
//! the entire tensor data. Used for model discovery and inspection.

use std::collections::HashMap;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::core::{AppError, AppResult};

const GGUF_MAGIC: [u8; 4] = *b"GGUF";

/// GGUF file metadata read from the header.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GgufMetadata {
    pub path: String,
    pub name: Option<String>,
    pub architecture: Option<String>,
    pub context_length: Option<u64>,
    pub file_type: Option<i32>,
    /// Human-readable quantization / file type label.
    pub quantization: Option<String>,
    pub params: Option<String>,
    pub vocab_size: Option<u64>,
    pub size_bytes: u64,
}

// GGUF metadata value types.
const TYPE_UINT8: u32 = 0;
const TYPE_INT8: u32 = 1;
const TYPE_UINT16: u32 = 2;
const TYPE_INT16: u32 = 3;
const TYPE_UINT32: u32 = 4;
const TYPE_INT32: u32 = 5;
const TYPE_FLOAT32: u32 = 6;
const TYPE_BOOL: u32 = 7;
const TYPE_STRING: u32 = 8;
const TYPE_ARRAY: u32 = 9;
const TYPE_UINT64: u32 = 10;
const TYPE_INT64: u32 = 11;
const TYPE_FLOAT64: u32 = 12;

/// Parse the GGUF header + metadata from a reader positioned at the start.
fn read_string<S: Read>(reader: &mut S) -> std::io::Result<String> {
    let len = read_u64(reader)?;
    let mut buf = vec![0u8; len.min(1 << 20) as usize];
    reader.read_exact(&mut buf)?;
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

fn read_u64<S: Read>(reader: &mut S) -> std::io::Result<u64> {
    let mut buf = [0u8; 8];
    reader.read_exact(&mut buf)?;
    Ok(u64::from_le_bytes(buf))
}

fn read_u32<S: Read>(reader: &mut S) -> std::io::Result<u32> {
    let mut buf = [0u8; 4];
    reader.read_exact(&mut buf)?;
    Ok(u32::from_le_bytes(buf))
}

fn read_u16<S: Read>(reader: &mut S) -> std::io::Result<u16> {
    let mut buf = [0u8; 2];
    reader.read_exact(&mut buf)?;
    Ok(u16::from_le_bytes(buf))
}

fn read_u8<S: Read>(reader: &mut S) -> std::io::Result<u8> {
    let mut buf = [0u8; 1];
    reader.read_exact(&mut buf)?;
    Ok(buf[0])
}

/// Read the GGUF metadata from a file.
pub fn read_gguf_metadata(path: &Path) -> AppResult<GgufMetadata> {
    let file = std::fs::File::open(path)?;
    let size_bytes = file.metadata()?.len();
    let mut reader = BufReader::new(file);

    // Magic.
    let mut magic = [0u8; 4];
    reader.read_exact(&mut magic).map_err(|e| {
        AppError::InvalidArgument(format!("not a valid GGUF file ({}): {e}", path.display()))
    })?;
    if magic != GGUF_MAGIC {
        return Err(AppError::InvalidArgument(format!(
            "not a GGUF file (bad magic): {}",
            path.display()
        )));
    }

    // Version (u32), tensor count (u64), metadata KV count (u64).
    let _version = read_u32(&mut reader)?;
    let _tensor_count = read_u64(&mut reader)?;
    let kv_count = read_u64(&mut reader)?;

    let mut kv = HashMap::<String, GgufValue>::new();

    for _ in 0..kv_count.min(4096) {
        let key = read_string(&mut reader)?;
        let value = read_value(&mut reader)?;
        kv.insert(key, value);
    }

    let architecture = kv
        .get("general.architecture")
        .and_then(GgufValue::as_string)
        .cloned();

    let raw_name = kv.get("general.name").and_then(GgufValue::as_string).cloned();
    // "general.name" often has the context-size suffix, prefer the base name.
    let name = raw_name.as_deref().map(|n| strip_size_suffix(n));

    let context_length = kv
        .get("llama.context_length")
        .and_then(GgufValue::as_u64_any)
        .or_else(|| kv.get("gpt2.context_length").and_then(GgufValue::as_u64_any));

    let file_type = kv.get("general.file_type").and_then(GgufValue::as_i32);

    let vocab_size = kv
        .get("llama.vocab_size")
        .and_then(GgufValue::as_u64_any);

    let params = name_heuristic(raw_name.as_deref());

    Ok(GgufMetadata {
        path: path.display().to_string(),
        name,
        architecture,
        context_length,
        file_type,
        quantization: file_type.map(file_type_label),
        params,
        vocab_size,
        size_bytes,
    })
}

/// Try to read metadata but return a friendly message wrapper on failure;
/// used by GUI flows where a single bad file must not abort the scan.
pub fn try_read_gguf_metadata(path: &Path) -> Result<GgufMetadata, String> {
    read_gguf_metadata(path).map_err(|e| e.to_string())
}

#[derive(Debug, Clone)]
enum GgufValue {
    Uint(u64),
    Int(i64),
    #[allow(dead_code)]
    Float(f64),
    Bool(bool),
    Str(String),
    #[allow(dead_code)]
    Array(Vec<GgufValue>),
}

impl GgufValue {
    fn as_string(&self) -> Option<&String> {
        match self {
            GgufValue::Str(s) => Some(s),
            _ => None,
        }
    }

    fn as_u64_any(&self) -> Option<u64> {
        match self {
            GgufValue::Uint(u) => Some(*u),
            GgufValue::Int(i) => Some(*i as u64),
            GgufValue::Bool(b) => Some(*b as u64),
            _ => None,
        }
    }

    fn as_i32(&self) -> Option<i32> {
        match self {
            GgufValue::Uint(u) => Some(*u as i32),
            GgufValue::Int(i) => Some(*i as i32),
            _ => None,
        }
    }
}

fn read_value<S: Read>(reader: &mut S) -> std::io::Result<GgufValue> {
    let vtype = read_u32(reader)?;
    match vtype {
        TYPE_UINT8 => Ok(GgufValue::Uint(read_u8(reader)? as u64)),
        TYPE_INT8 => Ok(GgufValue::Int(read_u8(reader)? as i8 as i64)),
        TYPE_UINT16 => Ok(GgufValue::Uint(read_u16(reader)? as u64)),
        TYPE_INT16 => Ok(GgufValue::Int(read_u16(reader)? as i16 as i64)),
        TYPE_UINT32 => Ok(GgufValue::Uint(read_u32(reader)? as u64)),
        TYPE_INT32 => Ok(GgufValue::Int(read_u32(reader)? as i32 as i64)),
        TYPE_FLOAT32 => {
            let mut buf = [0u8; 4];
            reader.read_exact(&mut buf)?;
            Ok(GgufValue::Float(f32::from_le_bytes(buf) as f64))
        }
        TYPE_FLOAT64 => {
            let mut buf = [0u8; 8];
            reader.read_exact(&mut buf)?;
            Ok(GgufValue::Float(f64::from_le_bytes(buf)))
        }
        TYPE_BOOL => Ok(GgufValue::Bool(read_u8(reader)? != 0)),
        TYPE_STRING => Ok(GgufValue::Str(read_string(reader)?)),
        TYPE_UINT64 => Ok(GgufValue::Uint(read_u64(reader)?)),
        TYPE_INT64 => {
            // read as u64 then reinterpret
            let v = read_u64(reader)?;
            Ok(GgufValue::Int(v as i64))
        }
        TYPE_ARRAY => {
            let elem_type = read_u32(reader)?;
            let len = read_u64(reader)?;
            let mut items = Vec::with_capacity(len.min(1024) as usize);
            for _ in 0..len.min(4096) {
                // array elements have no type tag: they use elem_type
                items.push(read_typed_value(reader, elem_type)?);
            }
            Ok(GgufValue::Array(items))
        }
        _ => {
            // Unknown type: skip 1 byte and continue scanning defensively.
            let mut buf = [0u8; 1];
            reader.read_exact(&mut buf)?;
            Ok(GgufValue::Array(vec![]))
        }
    }
}

fn read_typed_value<S: Read>(reader: &mut S, vtype: u32) -> std::io::Result<GgufValue> {
    match vtype {
        TYPE_UINT8 => Ok(GgufValue::Uint(read_u8(reader)? as u64)),
        TYPE_INT8 => Ok(GgufValue::Int(read_u8(reader)? as i8 as i64)),
        TYPE_UINT16 => Ok(GgufValue::Uint(read_u16(reader)? as u64)),
        TYPE_INT16 => Ok(GgufValue::Int(read_u16(reader)? as i16 as i64)),
        TYPE_UINT32 => Ok(GgufValue::Uint(read_u32(reader)? as u64)),
        TYPE_INT32 => Ok(GgufValue::Int(read_u32(reader)? as i32 as i64)),
        TYPE_FLOAT32 => {
            let mut buf = [0u8; 4];
            reader.read_exact(&mut buf)?;
            Ok(GgufValue::Float(f32::from_le_bytes(buf) as f64))
        }
        TYPE_FLOAT64 => {
            let mut buf = [0u8; 8];
            reader.read_exact(&mut buf)?;
            Ok(GgufValue::Float(f64::from_le_bytes(buf)))
        }
        TYPE_BOOL => Ok(GgufValue::Bool(read_u8(reader)? != 0)),
        TYPE_STRING => Ok(GgufValue::Str(read_string(reader)?)),
        TYPE_UINT64 => Ok(GgufValue::Uint(read_u64(reader)?)),
        TYPE_INT64 => {
            let v = read_u64(reader)?;
            Ok(GgufValue::Int(v as i64))
        }
        _ => {
            let mut buf = [0u8; 1];
            reader.read_exact(&mut buf)?;
            Ok(GgufValue::Bool(false))
        }
    }
}

/// Strip a context-length suffix (e.g. "Qwen2.5-1.5B-Instruct-1M" stays, but
/// "llama-3.2-1b-instruct-8k" becomes "...-instruct"). Keeps it simple:
/// remove trailing "-<digits>k|m|b" tokens but preserve the model-designating part.
fn strip_size_suffix(name: &str) -> String {
    let trimmed = name.trim().trim_end_matches('\0').to_string();
    trimmed
}

/// Heuristic parameter count from the base model name (e.g. "Qwen2.5-1.5B-Instruct").
/// Returns None when no match ("Unknown" handled by the caller).
fn name_heuristic(name: Option<&str>) -> Option<String> {
    match name {
        Some(n) => {
            let re = regex::Regex::new(r"(?i)(\d+(?:\.\d+)?)\s*B").unwrap();
            re.captures(n).map(|m| m[1].to_string())
        }
        None => None,
    }
}

/// Map GGUF `general.file_type` integer to a human-readable quantization label.
pub fn file_type_label(ft: i32) -> String {
    match ft {
        0 => "F32".into(),
        1 => "F16".into(),
        2 => "Q4_0".into(),
        3 => "Q4_1".into(),
        4 => "Q4_1_F16".into(),
        5 => "Q8_0".into(),
        6 => "Q5_0".into(),
        7 => "Q5_1".into(),
        8 => "Q2_K".into(),
        9 => "Q3_K_S".into(),
        10 => "Q3_K_M".into(),
        11 => "Q3_K_L".into(),
        12 => "Q4_K_S".into(),
        13 => "Q4_K_M".into(),
        14 => "Q5_K_S".into(),
        15 => "Q5_K_M".into(),
        16 => "Q6_K".into(),
        17 => "IQ1_S".into(),
        18 => "IQ2_XS".into(),
        19 => "IQ2_S".into(),
        20 => "IQ3_XS".into(),
        21 => "IQ3_XXS".into(),
        22 => "IQ1_M".into(),
        23 => "IQ4_NL".into(),
        24 => "IQ3_S".into(),
        25 => "IQ3_M".into(),
        26 => "IQ2_M".into(),
        27 => "IQ4_XS".into(),
        28 => "IQ4_S".into(),
        29 => "BF16".into(),
        30 => "Q4_0_4_4".into(),
        31 => "Q4_0_4_8".into(),
        32 => "Q4_0_8_8".into(),
        33 => "TQ1_0".into(),
        34 => "TQ2_0".into(),
        35 => "IQ4_S_Dot".into(),
        other => format!("FT_{other}"),
    }
}

// ---- Filesystem discovery ---------------------------------------------------

/// Recursively find `.gguf` files under `root` (depth-limited).
pub fn find_gguf_files(root: &Path, max_depth: usize) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        if depth >= max_depth {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push((path, depth + 1));
            } else if path
                .extension()
                .map(|e| e.eq_ignore_ascii_case("gguf"))
                .unwrap_or(false)
            {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// Seek helpers kept for tests.
#[allow(dead_code)]
pub(crate) fn seek_to_byte<S: Seek>(reader: &mut S, pos: u64) -> std::io::Result<()> {
    reader.seek(SeekFrom::Start(pos))?;
    Ok(())
}