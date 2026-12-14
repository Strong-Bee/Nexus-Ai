//! Conversation commands: create, list, update, delete, search.

use serde::Serialize;
use tauri::State;

use crate::core::{AppResult, AppState};
use crate::database::models::Conversation;
use crate::database::repo;

use super::conversation_inputs;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationCreated {
    pub id: String,
    pub title: String,
}

/// Create a new conversation. Returns the generated ID.
#[tauri::command]
pub async fn create_conversation(
    state: State<'_, AppState>,
    title: Option<String>,
    project_id: Option<String>,
    agent_mode: Option<String>,
    provider_id: Option<String>,
    model_id: Option<String>,
    system_prompt: Option<String>,
) -> AppResult<ConversationCreated> {
    let id = crate::core::next_id();
    let title = title.unwrap_or_else(|| "New conversation".to_string());
    let agent_mode = agent_mode.unwrap_or_else(|| "chat".to_string());
    repo::create_conversation(
        &state.db,
        &id,
        &title,
        project_id.as_deref(),
        &agent_mode,
        provider_id.as_deref(),
        model_id.as_deref(),
        system_prompt.as_deref(),
    )
    .await?;
    Ok(ConversationCreated { id, title })
}

/// List all conversations ordered by most recently updated.
#[tauri::command]
pub async fn list_conversations(
    state: State<'_, AppState>,
    project_id: Option<String>,
) -> AppResult<Vec<Conversation>> {
    match project_id {
        Some(pid) => repo::list_conversations_by_project(&state.db, &pid).await,
        None => repo::list_conversations(&state.db).await,
    }
}

/// Get a single conversation by ID.
#[tauri::command]
pub async fn get_conversation(state: State<'_, AppState>, id: String) -> AppResult<Conversation> {
    repo::get_conversation(&state.db, &id).await
}

/// Update conversation metadata (title, agent mode, system prompt, project).
#[tauri::command]
pub async fn update_conversation(
    state: State<'_, AppState>,
    payload: conversation_inputs::UpdateConversation,
) -> AppResult<()> {
    repo::update_conversation(
        &state.db,
        &payload.id,
        payload.title.as_deref(),
        payload.agent_mode.as_deref(),
        payload.system_prompt.as_deref(),
        payload.project_id.as_deref(),
    )
    .await
}

/// Delete a conversation and its messages.
#[tauri::command]
pub async fn delete_conversation(state: State<'_, AppState>, id: String) -> AppResult<()> {
    repo::delete_conversation(&state.db, &id).await
}

/// Search conversations by title (SQLite LIKE, case-insensitive for ASCII).
#[tauri::command]
pub async fn search_conversations(
    state: State<'_, AppState>,
    query: String,
) -> AppResult<Vec<Conversation>> {
    let pattern = format!("%{}%", query);
    let rows = sqlx::query_as::<_, Conversation>(
        "SELECT * FROM conversations WHERE title LIKE ? OR id = ? ORDER BY updated_at DESC",
    )
    .bind(&pattern)
    .bind(&query)
    .fetch_all(&state.db)
    .await?;
    Ok(rows)
}