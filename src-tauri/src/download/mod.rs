//! Model download subsystem: fetch GGUF models from Hugging Face and the
//! Local AI Zone catalog, stream to the models directory with progress events.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use tauri::Emitter;
use tokio::sync::Mutex;

use crate::core::{AppError, AppResult};

pub const LAZ_CATALOG: &str = "https://local-ai-zone.github.io/gguf_models.json";

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelListing {
    pub source: String,       // "huggingface" | "localaizone"
    pub name: String,         // display name
    pub repo: Option<String>, // HF repo id
    pub filename: String,
    pub quant: Option<String>,
    pub size_bytes: Option<i64>,
    pub ram_gb: Option<i64>,
    pub gpu_required: Option<bool>,
    pub downloads: Option<i64>,
    pub download_url: String,
    pub shards: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelFile {
    pub filename: String,
    pub size_bytes: Option<i64>,
    pub download_url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub id: String,
    pub filename: String,
    pub downloaded: u64,
    pub total: u64,
    pub percent: f64,
    pub part: u32,
    pub parts: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadDone {
    pub id: String,
    pub filename: String,
    pub path: String,
    pub size_bytes: u64,
}

// ---------------------------------------------------------------------------
// Local AI Zone catalog (cached)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
struct LazModel {
    #[serde(rename = "modelName", default)]
    model_name: Option<String>,
    #[serde(rename = "quantFormat", default)]
    quant_format: Option<String>,
    #[serde(rename = "fileSize", default)]
    file_size: Option<i64>,
    #[serde(rename = "directDownloadLink", default)]
    direct_download_link: Option<String>,
    #[serde(rename = "modelId", default)]
    model_id: Option<String>,
    #[serde(rename = "filename", default)]
    filename: Option<String>,
    #[serde(rename = "minRamGB", default)]
    min_ram_gb: Option<i64>,
    #[serde(rename = "gpuRequired", default)]
    gpu_required: Option<bool>,
    #[serde(rename = "downloadCount", default)]
    download_count: Option<i64>,
    #[serde(rename = "shardParts", default)]
    shard_parts: Option<i64>,
}

static LAZ_CACHE: OnceLock<Mutex<Option<(Instant, Arc<Vec<LazModel>>)>>> = OnceLock::new();

async fn load_laz_catalog() -> AppResult<Arc<Vec<LazModel>>> {
    let cache = LAZ_CACHE.get_or_init(|| Mutex::new(None));
    let mut guard = cache.lock().await;

    if let Some((at, data)) = guard.as_ref() {
        if at.elapsed() < Duration::from_secs(3600) {
            return Ok(data.clone());
        }
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .unwrap_or_default();
    let resp =
        client.get(LAZ_CATALOG).send().await.map_err(|e| {
            AppError::Internal(format!("failed to load Local AI Zone catalog: {e}"))
        })?;
    if !resp.status().is_success() {
        return Err(AppError::Internal(format!(
            "Local AI Zone catalog returned {}",
            resp.status()
        )));
    }
    let text = resp
        .text()
        .await
        .map_err(|e| AppError::Internal(format!("catalog read error: {e}")))?;
    let models: Vec<LazModel> = serde_json::from_str(&text)
        .map_err(|e| AppError::Internal(format!("catalog parse error: {e}")))?;
    let models = Arc::new(models);
    *guard = Some((Instant::now(), models.clone()));
    Ok(models)
}

/// Search the Local AI Zone catalog.
pub async fn local_ai_zone_search(query: &str, limit: usize) -> AppResult<Vec<ModelListing>> {
    let catalog = load_laz_catalog().await?;
    let q = query.trim().to_lowercase();

    let mut matches: Vec<&LazModel> = catalog
        .iter()
        .filter(|m| {
            // Skip entries without a usable download link.
            if m.direct_download_link
                .as_deref()
                .map(|s| s.trim().is_empty())
                .unwrap_or(true)
            {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            let name = m.model_name.as_deref().unwrap_or("").to_lowercase();
            let repo = m.model_id.as_deref().unwrap_or("").to_lowercase();
            let quant = m.quant_format.as_deref().unwrap_or("").to_lowercase();
            name.contains(&q) || repo.contains(&q) || quant.contains(&q)
        })
        .collect();

    // Most downloaded first.
    matches.sort_by(|a, b| {
        b.download_count
            .unwrap_or(0)
            .cmp(&a.download_count.unwrap_or(0))
    });
    matches.truncate(limit.clamp(1, 100));

    Ok(matches
        .into_iter()
        .map(|m| ModelListing {
            source: "localaizone".into(),
            name: m.model_name.clone().unwrap_or_default(),
            repo: m.model_id.clone(),
            filename: m.filename.clone().unwrap_or_default(),
            quant: m.quant_format.clone(),
            size_bytes: m.file_size.filter(|v| *v > 0),
            ram_gb: m.min_ram_gb.filter(|v| *v > 0),
            gpu_required: m.gpu_required,
            downloads: m.download_count,
            download_url: m.direct_download_link.clone().unwrap_or_default(),
            shards: m.shard_parts.unwrap_or(1).max(1),
        })
        .collect())
}

// ---------------------------------------------------------------------------
// Hugging Face
// ---------------------------------------------------------------------------

fn encode_path_segment(path: &str) -> String {
    // Keep slashes (repo subdirs); percent-encode spaces and a few unsafe chars.
    path.replace(' ', "%20")
        .replace('#', "%23")
        .replace('?', "%3F")
}

/// Normalize user input into an `owner/name` repo id.
/// Accepts `owner/name`, `https://huggingface.co/owner/name`, and `owner/name/tree/main`.
fn normalize_hf_repo(input: &str) -> String {
    let mut s = input.trim();
    for prefix in [
        "https://huggingface.co/",
        "http://huggingface.co/",
        "huggingface.co/",
    ] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest;
            break;
        }
    }
    if let Some((head, _)) = s.split_once("/tree/") {
        s = head;
    }
    if let Some((head, _)) = s.split_once("/blob/") {
        s = head;
    }
    s.trim_end_matches('/').trim_end_matches(".git").to_string()
}

/// List `.gguf` files in a Hugging Face repo.
pub async fn huggingface_list_files(repo: &str) -> AppResult<Vec<ModelFile>> {
    let repo = normalize_hf_repo(repo);
    if repo.is_empty() || !repo.contains('/') {
        return Err(AppError::invalid(
            "repo must look like 'owner/name' (e.g. bartowski/Qwen2.5-7B-Instruct-GGUF)",
        ));
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .unwrap_or_default();
    let url = format!("https://huggingface.co/api/models/{repo}?blobs=true");
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("Hugging Face request failed: {e}")))?;
    if !resp.status().is_success() {
        let status = resp.status();
        return Err(match status.as_u16() {
            401 | 404 => AppError::not_found(format!(
                "Hugging Face repo '{repo}' was not found or is private. Check the owner/name."
            )),
            429 => AppError::Internal(
                "Hugging Face is rate limiting requests. Try again in a minute.".into(),
            ),
            _ => AppError::Internal(format!("Hugging Face returned {status} for '{repo}'")),
        });
    }
    let json: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| AppError::Internal(format!("Hugging Face JSON error: {e}")))?;

    let mut files = Vec::new();
    if let Some(siblings) = json.get("siblings").and_then(|s| s.as_array()) {
        for sib in siblings {
            let Some(name) = sib.get("rfilename").and_then(|v| v.as_str()) else {
                continue;
            };
            if !name.to_lowercase().ends_with(".gguf") {
                continue;
            }
            let size = sib.get("size").and_then(|v| v.as_i64()).or_else(|| {
                sib.get("lfs")
                    .and_then(|l| l.get("size"))
                    .and_then(|v| v.as_i64())
            });
            files.push(ModelFile {
                download_url: format!(
                    "https://huggingface.co/{repo}/resolve/main/{}",
                    encode_path_segment(name)
                ),
                filename: name.to_string(),
                size_bytes: size,
            });
        }
    }
    // Smallest sizes last; sort by name for stability.
    files.sort_by(|a, b| a.filename.cmp(&b.filename));
    Ok(files)
}

// ---------------------------------------------------------------------------
// Download manager
// ---------------------------------------------------------------------------

#[derive(Default)]
pub struct DownloadManager {
    cancels: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

impl DownloadManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn cancel(&self, id: &str) {
        if let Some(flag) = self.cancels.lock().await.get(id) {
            flag.store(true, Ordering::SeqCst);
        }
    }
}

/// Expand a sharded GGUF URL like `...-00001-of-00003.gguf` into all part URLs.
fn expand_shards(url: &str, filename: &str, parts: i64) -> Vec<(String, String)> {
    if parts <= 1 {
        return vec![(url.to_string(), filename.to_string())];
    }
    let pat = regex::Regex::new(r"-(\d{5})-of-(\d{5})\.gguf$").unwrap();
    let mut out = Vec::new();
    for i in 1..=parts {
        let new_u = pat
            .replace(url, format!("-{i:05}-of-{parts:05}.gguf"))
            .to_string();
        let new_f = pat
            .replace(filename, format!("-{i:05}-of-{parts:05}.gguf"))
            .to_string();
        out.push((new_u, new_f));
    }
    out
}

fn sanitize_filename(name: &str) -> String {
    // Keep only the base name to avoid writing subdirectories unexpectedly.
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let cleaned: String = base
        .chars()
        .map(|c| if c.is_control() { '_' } else { c })
        .collect();
    if cleaned.to_lowercase().ends_with(".gguf") {
        cleaned
    } else {
        format!("{cleaned}.gguf")
    }
}

/// Download a GGUF model (single file or all shards) into `dest_dir`.
#[allow(clippy::too_many_arguments)]
pub async fn download_model(
    manager: &DownloadManager,
    app: &tauri::AppHandle,
    id: &str,
    url: &str,
    filename: &str,
    parts: i64,
    dest_dir: PathBuf,
    overwrite: bool,
) -> AppResult<DownloadDone> {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(AppError::invalid("download URL must be http(s)"));
    }
    std::fs::create_dir_all(&dest_dir)?;

    let cancel = Arc::new(AtomicBool::new(false));
    manager
        .cancels
        .lock()
        .await
        .insert(id.to_string(), cancel.clone());

    let result = do_download(app, id, url, filename, parts, &dest_dir, overwrite, &cancel).await;

    manager.cancels.lock().await.remove(id);
    result
}

async fn do_download(
    app: &tauri::AppHandle,
    id: &str,
    url: &str,
    filename: &str,
    parts: i64,
    dest_dir: &PathBuf,
    overwrite: bool,
    cancel: &Arc<AtomicBool>,
) -> AppResult<DownloadDone> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(60 * 60))
        .build()
        .unwrap_or_default();

    let shards = expand_shards(url, filename, parts);
    let total_parts = shards.len() as u32;

    let mut total_downloaded: u64 = 0;
    let mut total_size: u64 = 0;
    let mut last_emit = Instant::now();
    let mut first_path: Option<PathBuf> = None;

    for (idx, (part_url, part_name)) in shards.iter().enumerate() {
        let safe_name = sanitize_filename(part_name);
        let dest = dest_dir.join(&safe_name);

        if dest.exists() && !overwrite {
            // Skip already-downloaded part (likely a completed earlier shard).
            total_downloaded += std::fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
            total_size += total_downloaded;
            if first_path.is_none() {
                first_path = Some(dest.clone());
            }
            continue;
        }
        if first_path.is_none() {
            first_path = Some(dest.clone());
        }

        let resp = client
            .get(part_url)
            .send()
            .await
            .map_err(|e| AppError::Internal(format!("download request failed: {e}")))?;
        if !resp.status().is_success() {
            let _ = app.emit(
                "download://error",
                serde_json::json!({ "id": id, "error": format!("HTTP {} for {}", resp.status(), part_url) }),
            );
            return Err(AppError::Internal(format!(
                "download failed: HTTP {}",
                resp.status()
            )));
        }

        let part_size = resp.content_length().unwrap_or(0);
        total_size += part_size;

        let mut file = tokio::fs::File::create(&dest).await?;
        let mut stream = resp.bytes_stream();

        while let Some(chunk) = stream.next().await {
            if cancel.load(Ordering::SeqCst) {
                // Remove the partial file so it can be retried cleanly.
                drop(file);
                let _ = tokio::fs::remove_file(&dest).await;
                let _ = app.emit(
                    "download://error",
                    serde_json::json!({ "id": id, "error": "cancelled" }),
                );
                return Err(AppError::Internal("cancelled".into()));
            }
            let chunk = chunk.map_err(|e| AppError::Internal(format!("stream error: {e}")))?;
            use tokio::io::AsyncWriteExt;
            file.write_all(&chunk).await?;
            let len = chunk.len() as u64;
            total_downloaded += len;

            if last_emit.elapsed() >= Duration::from_millis(200) {
                last_emit = Instant::now();
                let percent = if total_size > 0 {
                    (total_downloaded as f64 / total_size as f64 * 100.0).min(100.0)
                } else {
                    0.0
                };
                let _ = app.emit(
                    "download://progress",
                    DownloadProgress {
                        id: id.to_string(),
                        filename: safe_name.clone(),
                        downloaded: total_downloaded,
                        total: total_size,
                        percent,
                        part: (idx + 1) as u32,
                        parts: total_parts,
                    },
                );
            }
        }
        use tokio::io::AsyncWriteExt;
        file.flush().await?;

        // Final per-part update.
        let percent = if total_size > 0 {
            (total_downloaded as f64 / total_size as f64 * 100.0).min(100.0)
        } else {
            100.0
        };
        let _ = app.emit(
            "download://progress",
            DownloadProgress {
                id: id.to_string(),
                filename: safe_name,
                downloaded: total_downloaded,
                total: total_size,
                percent,
                part: (idx + 1) as u32,
                parts: total_parts,
            },
        );
    }

    let path = first_path.unwrap_or_else(|| dest_dir.join(sanitize_filename(filename)));
    let done = DownloadDone {
        id: id.to_string(),
        filename: sanitize_filename(filename),
        path: path.display().to_string(),
        size_bytes: total_downloaded,
    };
    let _ = app.emit("download://done", done.clone());
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_filenames() {
        assert_eq!(sanitize_filename("BF16/model.gguf"), "model.gguf");
        assert_eq!(sanitize_filename("C:\\x\\y.gguf"), "y.gguf");
        assert_eq!(sanitize_filename("plain"), "plain.gguf");
    }

    #[test]
    fn expands_single_shard() {
        let v = expand_shards("https://x/a.gguf", "a.gguf", 1);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].0, "https://x/a.gguf");
    }

    #[test]
    fn expands_multi_shards() {
        let url = "https://x/M-00001-of-00003.gguf";
        let v = expand_shards(url, "M-00001-of-00003.gguf", 3);
        assert_eq!(v.len(), 3);
        assert!(v[2].0.ends_with("00003-of-00003.gguf"));
        assert!(v[1].1.ends_with("00002-of-00003.gguf"));
    }
}
