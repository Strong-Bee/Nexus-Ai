//! Agent commands: create, list, get, update, delete, and toggle custom AI agents.
//!
//! Agents are user-defined personas ("roles") with their own system prompt,
//! mode, sampling parameters and permissions — similar to custom bots.

use serde::Deserialize;
use tauri::State;

use crate::core::{AppError, AppResult, AppState};
use crate::database::models::Agent;
use crate::database::repo;

const VALID_MODES: [&str; 6] = ["chat", "code", "research", "mcp", "file", "autonomous"];
const VALID_PERMISSIONS: [&str; 3] = ["ask", "allow", "deny"];

fn validate_mode(mode: &str) -> AppResult<()> {
    if VALID_MODES.contains(&mode) {
        Ok(())
    } else {
        Err(AppError::invalid(format!("invalid agent mode: {mode}")))
    }
}

fn validate_permission(perm: &str) -> AppResult<()> {
    if VALID_PERMISSIONS.contains(&perm) {
        Ok(())
    } else {
        Err(AppError::invalid(format!("invalid permission: {perm}")))
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAgentPayload {
    pub name: String,
    #[serde(default = "default_mode")]
    pub mode: String,
    pub description: Option<String>,
    pub system_prompt: Option<String>,
    pub max_iterations: Option<i64>,
    pub max_tokens: Option<i64>,
    pub temperature: Option<f64>,
    #[serde(default = "default_permission")]
    pub permission: String,
    pub tools: Option<String>,
    pub enabled: Option<bool>,
}

fn default_mode() -> String {
    "chat".into()
}
fn default_permission() -> String {
    "ask".into()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAgentPayload {
    pub id: String,
    pub name: Option<String>,
    pub mode: Option<String>,
    pub description: Option<String>,
    pub system_prompt: Option<String>,
    pub max_iterations: Option<i64>,
    pub max_tokens: Option<i64>,
    pub temperature: Option<f64>,
    pub permission: Option<String>,
    pub tools: Option<String>,
    pub enabled: Option<bool>,
}

/// Create a custom agent. Returns the generated id.
#[tauri::command]
pub async fn create_agent(
    state: State<'_, AppState>,
    payload: CreateAgentPayload,
) -> AppResult<serde_json::Value> {
    let name = payload.name.trim();
    if name.is_empty() {
        return Err(AppError::invalid("agent name is required"));
    }
    validate_mode(&payload.mode)?;
    validate_permission(&payload.permission)?;

    let id = crate::core::next_id();
    repo::create_agent(
        &state.db,
        &id,
        name,
        &payload.mode,
        payload.description.as_deref(),
        payload.system_prompt.as_deref(),
        payload.max_iterations.unwrap_or(10),
        &payload.permission,
    )
    .await?;

    // Apply optional extended fields (tokens, temperature, tools, enabled) via update.
    let enabled = payload.enabled.unwrap_or(true);
    repo::update_agent(
        &state.db,
        &id,
        None,
        None,
        None,
        None,
        None,
        payload.max_tokens,
        payload.temperature,
        None,
        payload.tools.as_deref(),
        Some(enabled),
    )
    .await?;

    Ok(serde_json::json!({ "id": id }))
}

/// List all agents (enabled first, then by name).
#[tauri::command]
pub async fn list_agents(state: State<'_, AppState>) -> AppResult<Vec<Agent>> {
    repo::list_agents(&state.db).await
}

/// Get a single agent by id.
#[tauri::command]
pub async fn get_agent(state: State<'_, AppState>, id: String) -> AppResult<Agent> {
    repo::get_agent(&state.db, &id).await
}

/// Update an agent's editable fields.
#[tauri::command]
pub async fn update_agent(
    state: State<'_, AppState>,
    payload: UpdateAgentPayload,
) -> AppResult<()> {
    if let Some(mode) = &payload.mode {
        validate_mode(mode)?;
    }
    if let Some(perm) = &payload.permission {
        validate_permission(perm)?;
    }
    if let Some(name) = &payload.name {
        if name.trim().is_empty() {
            return Err(AppError::invalid("agent name cannot be empty"));
        }
    }
    repo::update_agent(
        &state.db,
        &payload.id,
        payload.name.as_deref(),
        payload.mode.as_deref(),
        payload.description.as_deref(),
        payload.system_prompt.as_deref(),
        payload.max_iterations,
        payload.max_tokens,
        payload.temperature,
        payload.permission.as_deref(),
        payload.tools.as_deref(),
        payload.enabled,
    )
    .await
}

/// Enable or disable an agent.
#[tauri::command]
pub async fn toggle_agent(
    state: State<'_, AppState>,
    id: String,
    enabled: bool,
) -> AppResult<()> {
    repo::set_agent_enabled(&state.db, &id, enabled).await
}

/// Delete an agent.
#[tauri::command]
pub async fn delete_agent(state: State<'_, AppState>, id: String) -> AppResult<()> {
    repo::delete_agent(&state.db, &id).await
}

/// Set (or clear) the avatar icon key for an agent. Stored in the `config` JSON column.
#[tauri::command]
pub async fn set_agent_avatar(
    state: State<'_, AppState>,
    id: String,
    avatar: Option<String>,
) -> AppResult<()> {
    let config = match avatar {
        Some(a) if !a.trim().is_empty() => Some(serde_json::json!({ "avatar": a.trim() }).to_string()),
        _ => None,
    };
    repo::set_agent_config(&state.db, &id, config.as_deref()).await
}