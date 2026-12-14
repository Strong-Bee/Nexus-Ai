//! Shared input payload structs for command handlers.
//!
//! Tauri 2 recommends passing a single deserialized struct for multi-field
//! commands (`Payload` style) to keep argument lists tidy and self-documenting.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateConversation {
    pub id: String,
    pub title: Option<String>,
    pub agent_mode: Option<String>,
    pub system_prompt: Option<String>,
    pub project_id: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProject {
    pub id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub instructions: Option<String>,
    pub path: Option<String>,
}