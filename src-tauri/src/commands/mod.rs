//! Tauri command modules.
//!
//! Each submodule registers `#[tauri::command]` handlers grouped by domain.
//! All handlers receive `State<'_, AppState>` and return `AppResult<T>` which
//! serendipitously serializes errors into `{ code, message }` objects.

pub mod agents;
pub mod app;
pub mod conversation_inputs;
pub mod conversations;
pub mod download;
pub mod files;
pub mod inference;
pub mod mcp;
pub mod messages;
pub mod models;
pub mod projects;
pub mod providers;
pub mod settings;
pub mod system;

use tauri::Manager;
use crate::core::AppError;

/// Inject the application data dir into conversations/messages commands.
pub(crate) fn data_dir(app: &tauri::AppHandle) -> Result<std::path::PathBuf, AppError> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Internal(format!("cannot resolve app data dir: {e}")))?;
    Ok(dir)
}