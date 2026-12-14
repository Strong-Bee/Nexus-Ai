//! App-level commands: version info, health check, and app data dir.

use serde::Serialize;
use tauri::State;

use crate::commands::data_dir;
use crate::core::{AppError, AppResult, AppState};

pub const APP_NAME: &str = "NEXUS AI Desktop";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: &'static str,
    pub version: &'static str,
    pub tauri_version: &'static str,
    pub data_dir: std::path::PathBuf,
    pub database_ready: bool,
}

/// Returns static application metadata plus the resolved data directory.
#[tauri::command]
pub async fn get_app_info(app: tauri::AppHandle, _state: State<'_, AppState>) -> AppResult<AppInfo> {
    let dir = data_dir(&app)?;
    Ok(AppInfo {
        name: APP_NAME,
        version: APP_VERSION,
        tauri_version: tauri::VERSION,
        data_dir: dir,
        database_ready: true,
    })
}

/// Lightweight liveness check used by the frontend on startup.
#[tauri::command]
pub async fn health_check(state: State<'_, AppState>) -> AppResult<serde_json::Value> {
    // Ensure the DB connection is alive.
    sqlx::query("SELECT 1")
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Database(super::super::database::DatabaseError::Sqlx(e)))?;
    Ok(serde_json::json!({
        "status": "ok",
        "database": "connected",
        "version": APP_VERSION,
    }))
}