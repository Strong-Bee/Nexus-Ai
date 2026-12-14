//! Agent commands: create, list, get, update, delete, and toggle custom AI agents.
//!
//! Agents are user-defined personas ("roles") with their own system prompt,
//! mode, sampling parameters and permissions — similar to custom bots.

use serde::Deserialize;
use tauri::{Emitter, State};

use crate::agents::engine::AgentRunConfig;
use crate::core::{AppError, AppResult, AppState};
use crate::database::models::Agent;
use crate::database::repo;
use crate::inference::client::ChatMessage;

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

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunAgentPayload {
    pub conversation_id: String,
    pub message: String,
    pub agent_id: Option<String>,
    pub provider_id: Option<String>,
    pub model: Option<String>,
    pub auto_approve: Option<bool>,
}

/// Run the agent execution loop in the background. Emits `agent://step`,
/// `agent://done` and `agent://error` events.
#[tauri::command]
pub async fn run_agent(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    payload: RunAgentPayload,
) -> AppResult<serde_json::Value> {
    if state.inference.is_active() {
        return Err(AppError::invalid("another generation is already running"));
    }

    // Resolve provider / local config.
    let model_name = payload.model.clone().unwrap_or_default();
    let (base_url, api_key) = if let Some(pid) = payload.provider_id.as_ref() {
        let provider = repo::get_provider(&state.db, pid).await?;
        let base = provider
            .base_url
            .ok_or_else(|| AppError::invalid("provider has no base URL"))?;
        let key =
            crate::security::secrets::get_secret(&crate::security::secrets::provider_key(pid))?;
        (base, key)
    } else {
        let host = state
            .get_setting("llama.server.host")
            .await
            .unwrap_or_else(|| "127.0.0.1".into());
        let port: u16 = state
            .get_setting("llama.server.port")
            .await
            .and_then(|p| p.parse().ok())
            .unwrap_or(8080);
        (
            format!("http://{host}:{port}/v1"),
            state.get_setting("llama.server.api_key").await,
        )
    };

    // Agent persona + iteration limit.
    let mut system_prompt: Option<String> = None;
    let mut max_iterations = state
        .get_setting("agents.max_iterations")
        .await
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(10);
    if let Some(aid) = payload.agent_id.as_ref() {
        if let Ok(agent) = repo::get_agent(&state.db, aid).await {
            system_prompt = agent.system_prompt;
            max_iterations = agent.max_iterations;
        }
    }

    // History from persisted messages (excluding the just-added user message).
    let stored = repo::list_messages(&state.db, &payload.conversation_id)
        .await
        .unwrap_or_default();
    let mut history: Vec<ChatMessage> = stored
        .iter()
        .filter(|m| m.role == "user" || m.role == "assistant")
        .map(|m| ChatMessage {
            role: m.role.clone(),
            content: m.content.clone(),
        })
        .collect();
    if let Some(last) = history.last() {
        if last.role == "user" && last.content == payload.message {
            history.pop();
        }
    }

    let cfg = AgentRunConfig {
        base_url,
        api_key,
        model: if model_name.is_empty() {
            None
        } else {
            Some(model_name)
        },
        system_prompt,
        max_iterations,
        auto_approve: payload.auto_approve.unwrap_or(false),
    };

    let app2 = app.clone();
    let state2 = state.inner().clone();
    let conv = payload.conversation_id.clone();
    let message = payload.message.clone();

    tauri::async_runtime::spawn(async move {
        match crate::agents::engine::run(&app2, &state2, &conv, &message, history, cfg).await {
            Ok(text) => {
                let id = crate::core::next_id();
                let _ = repo::create_message(
                    &state2.db, &id, &conv, "assistant", &text, None, None, None, None, None, None,
                )
                .await;
            }
            Err(e) => {
                let _ = app2.emit(
                    "agent://error",
                    serde_json::json!({ "conversationId": conv, "error": e.to_string() }),
                );
            }
        }
    });

    Ok(serde_json::json!({ "started": true, "conversationId": payload.conversation_id }))
}