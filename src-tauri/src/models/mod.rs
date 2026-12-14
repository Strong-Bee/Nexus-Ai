//! Model management: GGUF import, scanning, metadata inspection, and
//! load/unload orchestration through the local inference server.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::core::{AppError, AppResult};
use crate::inference::gguf;

/// GGUF file entry discovered by a directory scan.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GgufEntry {
    pub path: String,
    pub file_name: String,
    pub size_bytes: u64,
    pub name: Option<String>,
    pub architecture: Option<String>,
    pub quantization: Option<String>,
    pub context_length: Option<u64>,
    pub params: Option<String>,
}

/// Response model for the scan command.
#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GgufScanResult {
    pub models: Vec<GgufEntry>,
    pub errors: Vec<String>,
}

/// Scan directories (recursively, depth-limited) for GGUF files and inspect them.
pub async fn scan_directories(dirs: Vec<PathBuf>) -> GgufScanResult {
    let mut result = GgufScanResult::default();
    // Resolve breadth-first into a set, then sort for determinism.
    let mut files: Vec<PathBuf> = Vec::new();
    for dir in &dirs {
        if !dir.exists() {
            result.errors.push(format!("directory not found: {}", dir.display()));
            continue;
        }
        if dir.is_file() {
            if dir
                .extension()
                .map(|e| e.eq_ignore_ascii_case("gguf"))
                .unwrap_or(false)
            {
                files.push(dir.clone());
            }
            continue;
        }
        files.extend(gguf::find_gguf_files(dir, 4));
    }
    files.sort();
    files.dedup();

    for path in files {
        match inspect_path(&path) {
            Ok(m) => result.models.push(m),
            Err(e) => result.errors.push(e),
        }
    }
    result
}

/// Inspect a single GGUF file, returning a library entry.
fn inspect_path(path: &PathBuf) -> Result<GgufEntry, String> {
    let meta = gguf::try_read_gguf_metadata(path)?;
    Ok(GgufEntry {
        file_name: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        path: path.display().to_string(),
        size_bytes: meta.size_bytes,
        name: meta.name,
        architecture: meta.architecture,
        quantization: meta.quantization,
        context_length: meta.context_length,
        params: meta.params,
    })
}

/// Extract the params from a file name (e.g. `qwen2.5-1.5b-instruct-q4_k_m.gguf`).
#[allow(dead_code)]
fn params_from_filename(file_name: &str) -> Option<String> {
    let lower = file_name.to_lowercase();
    let re = regex::Regex::new(r"(\d+(?:\.\d+)?)b").ok()?;
    re.captures(&lower).map(|c| c[1].to_string())
}

/// Build an inference server configuration from settings + a chosen model path.
pub fn server_config_from(model_path: &str) -> AppResult<crate::inference::ServerConfig> {
    let mut cfg = crate::inference::ServerConfig::default();
    if !model_path.is_empty() {
        let p = PathBuf::from(model_path);
        if !p.is_file() {
            return Err(AppError::invalid(format!(
                "model file not found: {}",
                p.display()
            )));
        }
        cfg.model_path = Some(p);
    }
    Ok(cfg)
}

/// Build an inference config from settings + model info for the chat flow.
pub fn chat_config(
    host: &str,
    port: u16,
    model_name: Option<&str>,
    api_key: Option<&str>,
) -> crate::inference::InferenceConfig {
    crate::inference::InferenceConfig {
        base_url: format!("http://{host}:{port}/v1"),
        model: model_name.map(|s| s.to_string()),
        api_key: api_key.map(|s| s.to_string()),
        temperature: None,
        top_p: None,
        max_tokens: None,
    }
}