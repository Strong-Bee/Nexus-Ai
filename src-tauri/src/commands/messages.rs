//! Message commands: create, list, delete (per conversation).

use serde::Deserialize;
use tauri::State;

use crate::core::{AppResult, AppState};
use crate::database::models::Message;
use crate::database::repo;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMessagePayload {
    /// Optional client-generated id; keeps the UI and DB ids identical.
    pub id: Option<String>,
    pub conversation_id: String,
    pub role: String,
    pub content: String,
    pub model: Option<String>,
    pub provider: Option<String>,
    pub tool_calls: Option<String>,
    pub tool_call_id: Option<String>,
    pub usage: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageCreated {
    pub id: String,
}

/// Persist a single message in a conversation.
#[tauri::command]
pub async fn create_message(
    state: State<'_, AppState>,
    payload: CreateMessagePayload,
) -> AppResult<MessageCreated> {
    let id = payload
        .id
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(crate::core::next_id);
    repo::create_message(
        &state.db,
        &id,
        &payload.conversation_id,
        &payload.role,
        &payload.content,
        payload.model.as_deref(),
        payload.provider.as_deref(),
        payload.tool_calls.as_deref(),
        payload.tool_call_id.as_deref(),
        payload.usage.as_deref(),
        payload.error.as_deref(),
    )
    .await?;
    Ok(MessageCreated { id })
}

/// List all messages of a conversation, oldest first.
#[tauri::command]
pub async fn list_messages(
    state: State<'_, AppState>,
    conversation_id: String,
) -> AppResult<Vec<Message>> {
    repo::list_messages(&state.db, &conversation_id).await
}

/// Delete all messages in a conversation (keeps the conversation row).
#[tauri::command]
pub async fn clear_messages(state: State<'_, AppState>, conversation_id: String) -> AppResult<()> {
    repo::delete_messages(&state.db, &conversation_id).await
}

/// Edit the text of a single message.
#[tauri::command]
pub async fn update_message(
    state: State<'_, AppState>,
    id: String,
    content: String,
) -> AppResult<()> {
    if content.trim().is_empty() {
        return Err(crate::core::AppError::invalid("message content cannot be empty"));
    }
    repo::update_message(&state.db, &id, &content).await
}

/// Delete a single message.
#[tauri::command]
pub async fn delete_message(state: State<'_, AppState>, id: String) -> AppResult<()> {
    repo::delete_message(&state.db, &id).await
}