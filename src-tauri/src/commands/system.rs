//! System / server monitoring + local HTTP server lifecycle commands.

use tauri::State;

use crate::core::{AppResult, AppState};
use crate::monitoring;

/// Start the optional local HTTP server (OpenAI-compatible proxy).
#[tauri::command]
pub async fn start_http_server(state: State<'_, AppState>) -> AppResult<serde_json::Value> {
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

    // Upstream = local inference server.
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

    let actual = state
        .http
        .start(port, upstream, None, require_auth, auth_key)
        .await?;
    Ok(serde_json::json!({ "running": true, "port": actual }))
}

#[tauri::command]
pub async fn stop_http_server(state: State<'_, AppState>) -> AppResult<()> {
    state.http.stop().await;
    Ok(())
}

#[tauri::command]
pub async fn http_server_status(state: State<'_, AppState>) -> AppResult<serde_json::Value> {
    Ok(serde_json::json!({
        "running": state.http.is_running(),
        "port": state.http.port(),
    }))
}

/// Combined system + inference + http server stats for the monitor panel.
#[tauri::command]
pub async fn system_stats(state: State<'_, AppState>) -> AppResult<serde_json::Value> {
    let sys = monitoring::system_stats();
    let generation = state.inference.snapshot();
    Ok(serde_json::json!({
        "system": sys,
        "server": state.llama.status(),
        "generation": generation,
        "http": { "running": state.http.is_running(), "port": state.http.port() },
    }))
}