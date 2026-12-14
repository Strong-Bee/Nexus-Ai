//! Download commands: Hugging Face + Local AI Zone discovery and GGUF download.

use std::path::PathBuf;
use tauri::State;

use crate::core::{AppResult, AppState};
use crate::download::{self, ModelFile, ModelListing};

/// Search the Local AI Zone catalog (cached, refreshed hourly).
#[tauri::command]
pub async fn local_ai_zone_search(
    query: String,
    limit: Option<usize>,
) -> AppResult<Vec<ModelListing>> {
    download::local_ai_zone_search(&query, limit.unwrap_or(30)).await
}

/// List `.gguf` files available in a Hugging Face repo (owner/name).
#[tauri::command]
pub async fn huggingface_list_files(repo: String) -> AppResult<Vec<ModelFile>> {
    download::huggingface_list_files(&repo).await
}

/// Resolve the directory models are saved into (setting or default).
async fn models_dir(state: &AppState) -> PathBuf {
    let configured = state
        .get_setting("models.directory")
        .await
        .unwrap_or_default();
    if !configured.trim().is_empty() {
        PathBuf::from(configured)
    } else {
        state.data_dir.join("models")
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadStarted {
    pub id: String,
    pub directory: String,
}

/// Begin a background GGUF download. Progress is emitted on
/// `download://progress` / `download://done` / `download://error`.
#[tauri::command]
pub async fn start_model_download(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    url: String,
    filename: String,
    parts: Option<i64>,
    overwrite: Option<bool>,
) -> AppResult<DownloadStarted> {
    let dir = models_dir(&state).await;
    std::fs::create_dir_all(&dir)?;
    let directory = dir.display().to_string();

    let id = crate::core::next_id();
    let manager = state.downloads.clone();
    let app2 = app.clone();
    let id2 = id.clone();
    let parts = parts.unwrap_or(1).max(1);
    let overwrite = overwrite.unwrap_or(false);

    tauri::async_runtime::spawn(async move {
        let _ = download::download_model(
            &manager, &app2, &id2, &url, &filename, parts, dir, overwrite,
        )
        .await;
    });

    Ok(DownloadStarted { id, directory })
}

/// Cancel an in-flight download.
#[tauri::command]
pub async fn cancel_model_download(state: State<'_, AppState>, id: String) -> AppResult<()> {
    state.downloads.cancel(&id).await;
    Ok(())
}