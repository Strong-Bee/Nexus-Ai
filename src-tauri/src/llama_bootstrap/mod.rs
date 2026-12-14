//! Automatic llama.cpp runtime bootstrap.
//!
//! On first run (or when no `llama-server` is configured), download the latest
//! Windows x64 llama.cpp release from GitHub, extract it into the app data dir
//! and persist the executable path — so installing/downloading the app also
//! brings the model server.

use std::path::{Path, PathBuf};

use futures_util::StreamExt;
use serde::Deserialize;

use crate::core::{AppError, AppResult, AppState};

const RELEASES_API: &str = "https://api.github.com/repos/ggml-org/llama.cpp/releases/latest";

#[derive(Debug, Deserialize)]
struct Release {
    assets: Vec<Asset>,
}

#[derive(Debug, Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}

fn supports_avx2() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}

fn supports_avx() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        std::is_x86_feature_detected!("avx")
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}

/// Pick the best Windows x64 zip asset for this CPU.
fn pick_asset(assets: &[Asset]) -> Option<&Asset> {
    let candidates: Vec<&Asset> = assets
        .iter()
        .filter(|a| {
            let n = a.name.to_lowercase();
            n.contains("bin-win")
                && n.ends_with(".zip")
                && !n.contains("arm64")
                && !n.contains("cuda")
                && !n.contains("vulkan")
                && !n.contains("sycl")
                && !n.contains("hip")
                && !n.contains("opencl")
        })
        .collect();
    if candidates.is_empty() {
        return None;
    }
    let score = |name: &str| -> i32 {
        let n = name.to_lowercase();
        if n.contains("avx2") && supports_avx2() {
            return 100;
        }
        if n.contains("avx") && !n.contains("avx2") && supports_avx() {
            return 80;
        }
        if n.contains("noavx") {
            return 40;
        }
        if n.contains("cpu") || n.contains("x64") {
            return 50;
        }
        10
    };
    candidates
        .into_iter()
        .max_by_key(|a| score(&a.name))
        .map(|a| a)
}

async fn latest_asset(client: &reqwest::Client) -> AppResult<(String, String)> {
    let release: Release = client
        .get(RELEASES_API)
        .header("User-Agent", "nexus-ai-desktop")
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("llama.cpp release lookup failed: {e}")))?
        .json()
        .await
        .map_err(|e| AppError::Internal(format!("llama.cpp release parse failed: {e}")))?;
    let asset = pick_asset(&release.assets)
        .ok_or_else(|| AppError::Internal("no suitable llama.cpp Windows asset found".into()))?;
    Ok((asset.name.clone(), asset.browser_download_url.clone()))
}

async fn download_to_file(client: &reqwest::Client, url: &str, dest: &Path) -> AppResult<()> {
    let resp = client
        .get(url)
        .header("User-Agent", "nexus-ai-desktop")
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("llama.cpp download failed: {e}")))?;
    if !resp.status().is_success() {
        return Err(AppError::Internal(format!(
            "llama.cpp download returned {}",
            resp.status()
        )));
    }
    let total = resp.content_length().unwrap_or(0);
    let mut downloaded: u64 = 0;
    let mut file = tokio::fs::File::create(dest).await?;
    use tokio::io::AsyncWriteExt;
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| AppError::Internal(format!("download stream error: {e}")))?;
        file.write_all(&chunk).await?;
        downloaded += chunk.len() as u64;
        if total > 0 && downloaded % (8 * 1024 * 1024) < chunk.len() as u64 {
            tracing::info!(
                target: "nexus_ai",
                "llama.cpp download: {:.1}/{:.1} MB",
                downloaded as f64 / 1e6,
                total as f64 / 1e6
            );
        }
    }
    file.flush().await?;
    Ok(())
}

fn extract_zip(zip_path: &Path, dest: &Path) -> AppResult<()> {
    let file = std::fs::File::open(zip_path)?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| AppError::Internal(format!("invalid llama.cpp zip: {e}")))?;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| AppError::Internal(format!("zip entry error: {e}")))?;
        let Some(name) = entry.enclosed_name() else {
            continue;
        };
        let out_path = dest.join(name);
        if entry.is_dir() {
            std::fs::create_dir_all(&out_path)?;
            continue;
        }
        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut out = std::fs::File::create(&out_path)?;
        std::io::copy(&mut entry, &mut out)?;
    }
    Ok(())
}

fn find_executable(dir: &Path) -> Option<PathBuf> {
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let entries = std::fs::read_dir(&d).ok()?;
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if p
                .file_name()
                .map(|n| n.eq_ignore_ascii_case("llama-server.exe"))
                .unwrap_or(false)
            {
                return Some(p);
            }
        }
    }
    None
}

/// Ensure a llama-server executable is available. Downloads it once if needed.
/// Returns the resolved path when available.
pub async fn ensure_runtime(state: &AppState) -> AppResult<Option<PathBuf>> {
    // 1) Already configured.
    if let Some(setting) = state.get_setting("llama.server.executable").await {
        let p = PathBuf::from(setting.trim());
        if p.is_file() {
            return Ok(Some(p));
        }
    }

    // 2) Previously bootstrapped.
    let dir = state.data_dir.join("llama");
    let expected = dir.join("llama-server.exe");
    if expected.is_file() {
        let _ = state
            .set_setting("llama.server.executable", &expected.display().to_string())
            .await;
        return Ok(Some(expected));
    }

    // 3) Download & extract.
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(600))
        .build()
        .unwrap_or_default();
    let (name, url) = match latest_asset(&client).await {
        Ok(v) => v,
        Err(e) => {
            tracing::warn!(target: "nexus_ai", "llama.cpp bootstrap skipped: {e}");
            return Ok(None);
        }
    };
    tracing::info!(target: "nexus_ai", "bootstrapping llama.cpp ({name})");
    std::fs::create_dir_all(&dir)?;
    let zip_path = state.data_dir.join("llama-download.zip");
    if let Err(e) = download_to_file(&client, &url, &zip_path).await {
        tracing::warn!(target: "nexus_ai", "llama.cpp download failed: {e}");
        return Ok(None);
    }
    if let Err(e) = extract_zip(&zip_path, &dir) {
        tracing::warn!(target: "nexus_ai", "llama.cpp extract failed: {e}");
        let _ = std::fs::remove_file(&zip_path);
        return Ok(None);
    }
    let _ = std::fs::remove_file(&zip_path);

    let found = match find_executable(&dir) {
        Some(p) => p,
        None => {
            tracing::warn!(target: "nexus_ai", "llama-server.exe not found after extract");
            return Ok(None);
        }
    };
    let _ = state
        .set_setting("llama.server.executable", &found.display().to_string())
        .await;
    tracing::info!(target: "nexus_ai", "llama.cpp ready at {}", found.display());
    Ok(Some(found))
}