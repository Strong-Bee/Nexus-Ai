//! Startup automation: when enabled, auto-detect a model and start the local
//! llama-server on application launch (honouring the user's settings).

use std::path::PathBuf;

use crate::core::AppState;
use crate::database::models::Model;
use crate::database::repo;
use crate::inference::gguf;
use crate::inference::{LlamaServer, ServerConfig};

/// Run the auto-start routine. Intended to be spawned (non-blocking) at setup.
pub async fn auto_start_engine(state: AppState) {
    let enabled = state
        .get_setting("app.auto_start_server")
        .await
        .unwrap_or_else(|| "false".into());
    if enabled != "true" {
        tracing::debug!(target: "nexus_ai", "auto-start disabled by settings");
        return;
    }
    if state.llama.is_running().await {
        return;
    }

    let Some(model_path) = resolve_model_path(&state).await else {
        tracing::info!(target: "nexus_ai", "auto-start: no model configured or found");
        return;
    };

    // Ensure llama-server is available (downloads it once on first run).
    if let Ok(Some(_)) = crate::llama_bootstrap::ensure_runtime(&state).await {
        // executable path persisted in settings by the bootstrap
    }

    let cfg = build_config(&state, &model_path).await;
    let Some(exe) = LlamaServer::detect_executable(&cfg).await else {
        tracing::warn!(target: "nexus_ai", "auto-start: llama-server executable not found");
        return;
    };

    match state.llama.start(&cfg, exe).await {
        Ok(port) => tracing::info!(
            target: "nexus_ai",
            "auto-started llama-server on port {port} with {}",
            model_path.display()
        ),
        Err(e) => tracing::warn!(target: "nexus_ai", "auto-start failed: {e}"),
    }
}

/// Resolve which model to load, in priority order:
/// 1. explicit `llama.model.default` setting (path),
/// 2. default model in the database (is_default, local with an existing file),
/// 3. first any local model with an existing file,
/// 4. scan the configured models directory, import the first GGUF found.
async fn resolve_model_path(state: &AppState) -> Option<PathBuf> {
    // 1) explicit setting
    if let Some(setting) = state.get_setting("llama.model.default").await {
        let trimmed = setting.trim();
        if !trimmed.is_empty() {
            let pb = PathBuf::from(trimmed);
            if pb.is_file() {
                return Some(pb);
            }
        }
    }

    // 2) default model in DB
    if let Ok(Some(model)) = sqlx::query_as::<_, Model>(
        "SELECT * FROM models WHERE kind = 'local' AND path IS NOT NULL \
         ORDER BY is_default DESC, created_at ASC LIMIT 1",
    )
    .fetch_optional(&state.db)
    .await
    {
        if let Some(path) = model.path {
            let pb = PathBuf::from(path);
            if pb.is_file() {
                return Some(pb);
            }
        }
    }

    // 3) scan the configured models directory, import the first GGUF
    let dir = state
        .get_setting("models.directory")
        .await
        .unwrap_or_default();
    if !dir.trim().is_empty() {
        let root = PathBuf::from(dir.trim());
        if root.exists() {
            if let Some(first) = gguf::find_gguf_files(&root, 4).into_iter().next() {
                import_if_needed(state, &first).await;
                return Some(first);
            }
        }
    }

    None
}

/// Register a discovered GGUF file as the default model (best effort).
async fn import_if_needed(state: &AppState, path: &PathBuf) {
    let Ok(meta) = gguf::read_gguf_metadata(path) else {
        return;
    };
    let id = crate::core::next_id();
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| id.clone());
    let name = meta.name.clone().unwrap_or(file_name);
    let _ = repo::create_model(
        &state.db,
        &id,
        None,
        &name,
        meta.name.as_deref(),
        "local",
        Some(&path.display().to_string()),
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
    .await;
    let _ = repo::set_default_model(&state.db, &id).await;
}

/// Start the optional local HTTP API server if enabled in settings.
pub async fn maybe_start_http(state: AppState) {
    let enabled = state
        .get_setting("api.server.enabled")
        .await
        .unwrap_or_else(|| "false".into());
    if enabled != "true" || state.http.is_running() {
        return;
    }
    let port: u16 = state
        .get_setting("api.server.port")
        .await
        .and_then(|p| p.parse().ok())
        .unwrap_or(8081);
    let require_auth = state
        .get_setting("api.server.require_auth")
        .await
        .map(|v| v == "true")
        .unwrap_or(false);
    let auth_key = state.get_setting("api.server.api_key").await;
    let host = state
        .get_setting("llama.server.host")
        .await
        .unwrap_or_else(|| "127.0.0.1".into());
    let inference_port: u16 = state
        .get_setting("llama.server.port")
        .await
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let upstream = format!("http://{host}:{inference_port}/v1");
    match state
        .http
        .start(port, upstream, None, require_auth, auth_key)
        .await
    {
        Ok(p) => tracing::info!(target: "nexus_ai", "local API server listening on 127.0.0.1:{p}"),
        Err(e) => tracing::warn!(target: "nexus_ai", "failed to start API server: {e}"),
    }
}
async fn build_config(state: &AppState, model_path: &PathBuf) -> ServerConfig {
    let mut cfg = ServerConfig::default();
    if let Some(h) = state.get_setting("llama.server.host").await {
        if !h.trim().is_empty() {
            cfg.host = h;
        }
    }
    if let Some(p) = state.get_setting("llama.server.port").await {
        if let Ok(port) = p.parse::<u16>() {
            cfg.port = port;
        }
    }
    if let Some(e) = state.get_setting("llama.server.executable").await {
        if !e.trim().is_empty() {
            cfg.executable = Some(PathBuf::from(e));
        }
    }
    if let Some(c) = state.get_setting("llama.model.context_size").await {
        if let Ok(c) = c.parse::<i64>() {
            cfg.context_size = c;
        }
    }
    if let Some(g) = state.get_setting("hardware.gpu_layers").await {
        if let Ok(g) = g.parse::<i64>() {
            cfg.gpu_layers = Some(g);
        }
    }
    if let Some(t) = state.get_setting("hardware.cpu_threads").await {
        if let Ok(t) = t.parse::<i64>() {
            if t > 0 {
                cfg.cpu_threads = Some(t);
            }
        }
    }
    if let Some(b) = state.get_setting("hardware.batch_size").await {
        if let Ok(b) = b.parse::<i64>() {
            cfg.batch_size = Some(b);
        }
    }
    cfg.model_path = Some(model_path.clone());
    cfg
}

/// Auto-connect enabled MCP servers marked for auto-connect (best effort).
pub async fn maybe_connect_mcp(state: AppState) {
    let auto = state
        .get_setting("app.auto_connect_mcp")
        .await
        .unwrap_or_else(|| "true".into());
    if auto != "true" {
        return;
    }
    let servers = match repo::list_mcp_servers(&state.db).await {
        Ok(s) => s,
        Err(_) => return,
    };
    for server in servers {
        if server.enabled == 1 && server.auto_connect == 1 {
            if let Err(e) = state.mcp.connect(&server).await {
                tracing::warn!(target: "nexus_ai", "MCP auto-connect failed for {}: {e}", server.name);
            }
        }
    }
}