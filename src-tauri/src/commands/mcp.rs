//! MCP server management commands (CRUD + enable/disable).
//!
//! Protocol client (connect, tools/list, tools/call) is implemented incrementally;
//! these commands manage the persisted server configuration.

use serde::Deserialize;
use tauri::State;

use crate::core::{AppError, AppResult, AppState};
use crate::database::models::McpServer;
use crate::database::repo;

const TRANSPORTS: [&str; 3] = ["stdio", "http", "sse"];
const PERMISSIONS: [&str; 3] = ["ask", "allow", "deny"];

fn validate_transport(t: &str) -> AppResult<()> {
    if TRANSPORTS.contains(&t) {
        Ok(())
    } else {
        Err(AppError::invalid(format!("invalid transport: {t}")))
    }
}

fn validate_permission(p: &str) -> AppResult<()> {
    if PERMISSIONS.contains(&p) {
        Ok(())
    } else {
        Err(AppError::invalid(format!("invalid permission: {p}")))
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMcpPayload {
    pub name: String,
    pub transport: String,
    pub command: Option<String>,
    pub args: Option<String>,
    pub url: Option<String>,
    pub env: Option<String>,
    pub working_dir: Option<String>,
    pub permission: Option<String>,
    pub enabled: Option<bool>,
    pub auto_connect: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMcpPayload {
    pub id: String,
    pub name: Option<String>,
    pub transport: Option<String>,
    pub command: Option<String>,
    pub args: Option<String>,
    pub url: Option<String>,
    pub env: Option<String>,
    pub working_dir: Option<String>,
    pub permission: Option<String>,
    pub enabled: Option<bool>,
    pub auto_connect: Option<bool>,
}

#[tauri::command]
pub async fn create_mcp_server(
    state: State<'_, AppState>,
    payload: CreateMcpPayload,
) -> AppResult<serde_json::Value> {
    if payload.name.trim().is_empty() {
        return Err(AppError::invalid("server name is required"));
    }
    validate_transport(&payload.transport)?;
    let permission = payload.permission.unwrap_or_else(|| "ask".into());
    validate_permission(&permission)?;

    let id = crate::core::next_id();
    repo::create_mcp_server(
        &state.db,
        &id,
        payload.name.trim(),
        &payload.transport,
        payload.command.as_deref(),
        payload.args.as_deref(),
        payload.url.as_deref(),
        payload.env.as_deref(),
        payload.working_dir.as_deref(),
        &permission,
    )
    .await?;

    // Apply optional flags.
    let enabled = payload.enabled.unwrap_or(true);
    let auto_connect = payload.auto_connect.unwrap_or(true);
    repo::update_mcp_server(
        &state.db, &id, None, None, None, None, None, None, None, None, Some(enabled), Some(auto_connect),
    )
    .await?;

    Ok(serde_json::json!({ "id": id }))
}

#[tauri::command]
pub async fn list_mcp_servers(state: State<'_, AppState>) -> AppResult<Vec<McpServer>> {
    repo::list_mcp_servers(&state.db).await
}

#[tauri::command]
pub async fn get_mcp_server(state: State<'_, AppState>, id: String) -> AppResult<McpServer> {
    repo::get_mcp_server(&state.db, &id).await
}

#[tauri::command]
pub async fn update_mcp_server(
    state: State<'_, AppState>,
    payload: UpdateMcpPayload,
) -> AppResult<()> {
    if let Some(t) = &payload.transport {
        validate_transport(t)?;
    }
    if let Some(p) = &payload.permission {
        validate_permission(p)?;
    }
    repo::update_mcp_server(
        &state.db,
        &payload.id,
        payload.name.as_deref(),
        payload.transport.as_deref(),
        payload.command.as_deref(),
        payload.args.as_deref(),
        payload.url.as_deref(),
        payload.env.as_deref(),
        payload.working_dir.as_deref(),
        payload.permission.as_deref(),
        payload.enabled,
        payload.auto_connect,
    )
    .await
}

#[tauri::command]
pub async fn toggle_mcp_server(
    state: State<'_, AppState>,
    id: String,
    enabled: bool,
) -> AppResult<()> {
    repo::set_mcp_server_enabled(&state.db, &id, enabled).await
}

#[tauri::command]
pub async fn delete_mcp_server(state: State<'_, AppState>, id: String) -> AppResult<()> {
    repo::delete_mcp_server(&state.db, &id).await
}