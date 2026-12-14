//! Model commands: scan directories, import/inspect GGUF, load/unload.

use std::path::PathBuf;
use tauri::State;

use crate::core::{AppError, AppResult, AppState};
use crate::database::repo;
use crate::inference::ServerConfig;
use crate::models::{GgufEntry, GgufScanResult};

/// Scan configured model directories for GGUF files (returns entries + errors).
#[tauri::command]
pub async fn scan_model_directories(
    _state: State<'_, AppState>,
    directories: Vec<String>,
) -> AppResult<GgufScanResult> {
    let dirs: Vec<PathBuf> = directories.into_iter().map(PathBuf::from).collect();
    Ok(crate::models::scan_directories(dirs).await)
}

/// Inspect a single GGUF file without registering it.
#[tauri::command]
pub async fn inspect_gguf_file(_state: State<'_, AppState>, path: String) -> AppResult<GgufEntry> {
    let p = PathBuf::from(&path);
    if !p.is_file() {
        return Err(AppError::invalid(format!("file not found: {}", p.display())));
    }
    let meta = crate::inference::gguf::read_gguf_metadata(&p)?;
    Ok(GgufEntry {
        file_name: p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        path: p.display().to_string(),
        size_bytes: meta.size_bytes,
        name: meta.name,
        architecture: meta.architecture,
        quantization: meta.quantization,
        context_length: meta.context_length,
        params: meta.params,
    })
}

/// Import (register) a model into the models table.
#[tauri::command]
pub async fn import_model(
    state: State<'_, AppState>,
    path: String,
    display_name: Option<String>,
) -> AppResult<serde_json::Value> {
    let p = PathBuf::from(&path);
    if !p.is_file() {
        return Err(AppError::invalid(format!("file not found: {}", p.display())));
    }
    let meta = crate::inference::gguf::read_gguf_metadata(&p).map_err(|e| match e {
        AppError::InvalidArgument(s) => AppError::invalid(s),
        other => other,
    })?;

    let id = crate::core::next_id();
    let name = meta
        .name
        .clone()
        .unwrap_or_else(|| {
            p.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| id.clone())
        });
    let display = display_name.unwrap_or_else(|| meta.name.clone().unwrap_or_else(|| name.clone()));

    repo::create_model(
        &state.db,
        &id,
        None,
        &name,
        Some(&display),
        "local",
        Some(&path),
        Some(meta.size_bytes as i64),
        meta.quantization.as_deref(),
        meta.context_length.unwrap_or(8192) as i64,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    )
    .await?;

    Ok(serde_json::json!({
        "id": id,
        "name": name,
        "displayName": display,
        "path": path,
        "sizeBytes": meta.size_bytes,
        "quantization": meta.quantization,
        "contextLength": meta.context_length,
        "architecture": meta.architecture,
        "params": meta.params,
    }))
}

/// List all registered (imported) models.
#[tauri::command]
pub async fn list_models(state: State<'_, AppState>) -> AppResult<Vec<crate::database::models::Model>> {
    repo::list_models(&state.db).await
}

/// Remove an imported model record (does not delete the file).
#[tauri::command]
pub async fn delete_model(state: State<'_, AppState>, id: String) -> AppResult<()> {
    repo::delete_model(&state.db, &id).await
}

/// Load a model into the llama-server (starts the managed process).
#[tauri::command]
pub async fn load_model(
    state: State<'_, AppState>,
    model_id: String,
    ctx_size: Option<i64>,
    gpu_layers: Option<i64>,
    cpu_threads: Option<i64>,
) -> AppResult<serde_json::Value> {
    // Look up model by id OR by path (allow passing a path directly).
    let model = match repo::get_model(&state.db, &model_id).await {
        Ok(m) => Some(m),
        Err(_) if PathBuf::from(&model_id).is_file() => None,
        Err(e) => return Err(e),
    };

    let path = model
        .as_ref()
        .map(|m| m.path.clone().unwrap_or_default())
        .unwrap_or_else(|| model_id.clone());
    if path.is_empty() {
        return Err(AppError::invalid("model has no local path"));
    }

    let mut cfg = ServerConfig::default();
    // Pull host/port from settings if present.
    if let Some(host) = state.get_setting("llama.server.host").await {
        cfg.host = host;
    }
    if let Some(port) = state.get_setting("llama.server.port").await {
        if let Ok(p) = port.parse::<u16>() {
            cfg.port = p;
        }
    }
    if let Some(exec) = state.get_setting("llama.server.executable").await {
        if !exec.trim().is_empty() {
            cfg.executable = Some(PathBuf::from(exec));
        }
    }
    cfg.model_path = Some(PathBuf::from(&path));
    if let Some(c) = ctx_size {
        cfg.context_size = c;
    }
    if let Some(l) = gpu_layers {
        cfg.gpu_layers = Some(l);
    }
    if let Some(t) = cpu_threads {
        cfg.cpu_threads = Some(t);
    }

    let mut exe = crate::inference::server::LlamaServer::detect_executable(&cfg).await;
    if exe.is_none() {
        // Bootstrap llama.cpp if it is not installed yet.
        if let Ok(Some(path)) = crate::llama_bootstrap::ensure_runtime(&state).await {
            cfg.executable = Some(path.clone());
            exe = Some(path);
        }
    }
    let Some(exe) = exe else {
        return Err(AppError::invalid(
            "llama-server executable not found and automatic download failed. Install llama.cpp (https://github.com/ggml-org/llama.cpp) or set the executable path in Settings.",
        ));
    };

    let port = state.llama.start(&cfg, exe).await?;
    let _ = port;
    // Remember the last successfully loaded model for auto-start / "Auto".
    let _ = state.set_setting("llama.model.default", &path).await;

    Ok(serde_json::json!({
        "loaded": true,
        "modelId": model_id,
        "path": path,
        "server": {
            "host": cfg.host,
            "port": cfg.port,
        },
    }))
}

/// Stop the inference server (unloads the model).
#[tauri::command]
pub async fn unload_model(state: State<'_, AppState>) -> AppResult<()> {
    state.llama.stop().await
}

/// Current inference server + model status.
#[tauri::command]
pub async fn model_status(state: State<'_, AppState>) -> AppResult<serde_json::Value> {
    let status = state.llama.status();
    let snapshot = state.inference.snapshot();
    Ok(serde_json::json!({
        "server": status,
        "generation": snapshot,
    }))
}

/// Return (and create) the default models directory under the app data dir.
/// Used by the UI as the suggested storage location.
#[tauri::command]
pub async fn default_models_directory(state: State<'_, AppState>) -> AppResult<String> {
    let dir = state.data_dir.join("models");
    std::fs::create_dir_all(&dir)?;
    Ok(dir.display().to_string())
}

/// Ensure the llama.cpp runtime (llama-server) is available, downloading it on
/// first use if necessary.
#[tauri::command]
pub async fn ensure_llama_runtime(state: State<'_, AppState>) -> AppResult<serde_json::Value> {
    match crate::llama_bootstrap::ensure_runtime(&state).await {
        Ok(Some(path)) => Ok(serde_json::json!({
            "ready": true,
            "path": path.display().to_string(),
        })),
        Ok(None) => Ok(serde_json::json!({ "ready": false })),
        Err(e) => Err(e),
    }
}