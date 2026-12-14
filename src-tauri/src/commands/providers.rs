//! Provider commands: CRUD, secure API-key storage, and connection testing.

use serde::Deserialize;
use tauri::State;

use crate::core::{AppError, AppResult, AppState};
use crate::database::models::Provider;
use crate::database::repo;
use crate::providers::probe::{probe_endpoint, ProviderTestResult};
use crate::security::secrets;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProviderPayload {
    pub name: String,
    pub kind: String,         // local | cloud | custom
    pub provider_type: String, // llamacpp | lmstudio | ollama | openai | anthropic | gemini | openrouter | custom
    pub base_url: Option<String>,
    pub api_key: Option<String>,
    pub is_default: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProviderPayload {
    pub id: String,
    pub name: Option<String>,
    pub kind: Option<String>,
    pub provider_type: Option<String>,
    pub base_url: Option<String>,
    /// When provided (non-null), replaces the stored key. Empty string clears it.
    pub api_key: Option<String>,
    pub enabled: Option<bool>,
}

fn validate_kind(kind: &str) -> AppResult<()> {
    if ["local", "cloud", "custom"].contains(&kind) {
        Ok(())
    } else {
        Err(AppError::invalid(format!("invalid provider kind: {kind}")))
    }
}

/// Create a provider. Stores the API key in the OS credential store.
#[tauri::command]
pub async fn create_provider(
    state: State<'_, AppState>,
    payload: CreateProviderPayload,
) -> AppResult<serde_json::Value> {
    if payload.name.trim().is_empty() {
        return Err(AppError::invalid("provider name is required"));
    }
    validate_kind(&payload.kind)?;
    let id = crate::core::next_id();
    repo::create_provider(
        &state.db,
        &id,
        payload.name.trim(),
        &payload.kind,
        &payload.provider_type,
        payload.base_url.as_deref(),
        None,
        None,
    )
    .await?;

    if let Some(key) = payload.api_key.as_ref() {
        if !key.trim().is_empty() {
            secrets::set_secret(&secrets::provider_key(&id), key.trim())?;
        }
    }
    if payload.is_default.unwrap_or(false) {
        repo::set_default_provider(&state.db, &id).await?;
    }
    Ok(serde_json::json!({ "id": id }))
}

#[tauri::command]
pub async fn list_providers(state: State<'_, AppState>) -> AppResult<Vec<Provider>> {
    repo::list_providers(&state.db).await
}

#[tauri::command]
pub async fn get_provider(state: State<'_, AppState>, id: String) -> AppResult<Provider> {
    repo::get_provider(&state.db, &id).await
}

#[tauri::command]
pub async fn update_provider(
    state: State<'_, AppState>,
    payload: UpdateProviderPayload,
) -> AppResult<()> {
    if let Some(kind) = &payload.kind {
        validate_kind(kind)?;
    }
    repo::update_provider(
        &state.db,
        &payload.id,
        payload.name.as_deref(),
        payload.kind.as_deref(),
        payload.provider_type.as_deref(),
        payload.base_url.as_deref(),
        None,
        payload.enabled,
    )
    .await?;

    if let Some(key) = payload.api_key.as_ref() {
        let k = secrets::provider_key(&payload.id);
        if key.trim().is_empty() {
            secrets::delete_secret(&k)?;
        } else {
            secrets::set_secret(&k, key.trim())?;
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn delete_provider(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let _ = secrets::delete_secret(&secrets::provider_key(&id));
    repo::delete_provider(&state.db, &id).await
}

#[tauri::command]
pub async fn set_default_provider(state: State<'_, AppState>, id: String) -> AppResult<()> {
    repo::set_default_provider(&state.db, &id).await
}

#[tauri::command]
pub async fn toggle_provider(
    state: State<'_, AppState>,
    id: String,
    enabled: bool,
) -> AppResult<()> {
    repo::set_provider_enabled(&state.db, &id, enabled).await
}

/// Whether an API key is stored for this provider.
#[tauri::command]
pub async fn has_provider_key(_state: State<'_, AppState>, id: String) -> AppResult<bool> {
    Ok(secrets::has_secret(&secrets::provider_key(&id)))
}

/// Set (or clear) a provider's API key.
#[tauri::command]
pub async fn set_provider_key(
    _state: State<'_, AppState>,
    id: String,
    api_key: String,
) -> AppResult<()> {
    let k = secrets::provider_key(&id);
    if api_key.trim().is_empty() {
        secrets::delete_secret(&k)
    } else {
        secrets::set_secret(&k, api_key.trim())
    }
}

/// Test a stored provider (uses its base URL + saved key).
#[tauri::command]
pub async fn test_saved_provider(
    state: State<'_, AppState>,
    id: String,
) -> AppResult<ProviderTestResult> {
    let provider = repo::get_provider(&state.db, &id).await?;
    let base = provider
        .base_url
        .ok_or_else(|| AppError::invalid("provider has no base URL"))?;
    let key = secrets::get_secret(&secrets::provider_key(&id))?;
    probe_endpoint(&base, key).await
}

/// Probe an ad-hoc base URL (with an optional key) — used before saving.
#[tauri::command]
pub async fn test_provider_connection(
    base_url: String,
    api_key: Option<String>,
) -> AppResult<ProviderTestResult> {
    probe_endpoint(&base_url, api_key).await
}