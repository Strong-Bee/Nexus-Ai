//! Settings commands: get/set/delete key-value user settings.

use std::collections::BTreeMap;
use tauri::State;

use crate::core::{AppResult, AppState};
use crate::database;

/// Return all settings as a flat key/value map.
#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> AppResult<BTreeMap<String, String>> {
    let settings = state
        .session
        .settings
        .read()
        .await
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    Ok(settings)
}

/// Get a single setting with an optional default.
#[tauri::command]
pub async fn get_setting(
    state: State<'_, AppState>,
    key: String,
    default: Option<String>,
) -> AppResult<String> {
    let value = state.get_setting(&key).await;
    Ok(value.unwrap_or_else(|| default.unwrap_or_default()))
}

/// Set (upsert) a setting by key.
#[tauri::command]
pub async fn set_setting(state: State<'_, AppState>, key: String, value: String) -> AppResult<()> {
    state.set_setting(&key, &value).await
}

/// Set multiple settings in one call (returns updated map).
#[tauri::command]
pub async fn set_settings(
    state: State<'_, AppState>,
    settings: BTreeMap<String, String>,
) -> AppResult<BTreeMap<String, String>> {
    for (k, v) in &settings {
        state.set_setting(k, v).await?;
    }
    get_settings(state).await
}

/// Delete a setting by key.
#[tauri::command]
pub async fn delete_setting(state: State<'_, AppState>, key: String) -> AppResult<()> {
    database::delete_setting(&state.db, &key).await?;
    state
        .session
        .settings
        .write()
        .await
        .retain(|(k, _)| k != &key);
    Ok(())
}