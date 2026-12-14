//! Database model structs shared across repositories and commands.
//!
//! These mirror the tables defined in `src-tauri/migrations/0001_initial_schema.sql`.
//! JSON columns (`tool_calls`, `usage`, `args`, `env`, `config`, ...) are kept as
//! strings at the persistence layer and parsed by the command layer.
//!
//! Structs that are only constructed by integration tests get `#[allow(dead_code)]`.

#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Conversation {
    pub id: String,
    pub title: String,
    pub project_id: Option<String>,
    pub agent_mode: String,
    pub provider_id: Option<String>,
    pub model_id: Option<String>,
    pub system_prompt: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Message {
    pub id: String,
    pub conversation_id: String,
    pub role: String,
    pub content: String,
    pub model: Option<String>,
    pub provider: Option<String>,
    pub tool_calls: Option<String>,
    pub tool_call_id: Option<String>,
    pub usage: Option<String>,
    pub error: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub instructions: Option<String>,
    pub path: Option<String>,
    pub model_id: Option<String>,
    pub provider_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ProjectFile {
    pub id: String,
    pub project_id: String,
    pub path: String,
    pub mime_type: Option<String>,
    pub size_bytes: Option<i64>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Provider {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub provider_type: String,
    pub base_url: Option<String>,
    pub api_key_ref: Option<String>,
    pub enabled: i64,
    pub is_default: i64,
    pub config: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub id: String,
    pub provider_id: Option<String>,
    pub name: String,
    pub display_name: Option<String>,
    pub kind: String,
    pub path: Option<String>,
    pub size_bytes: Option<i64>,
    pub quantization: Option<String>,
    pub context_size: i64,
    pub temperature: Option<f64>,
    pub top_p: Option<f64>,
    pub top_k: Option<i64>,
    pub repeat_penalty: Option<f64>,
    pub gpu_layers: Option<i64>,
    pub cpu_threads: Option<i64>,
    pub batch_size: Option<i64>,
    pub is_default: i64,
    pub config: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct McpServer {
    pub id: String,
    pub name: String,
    pub transport: String,
    pub command: Option<String>,
    pub args: Option<String>,
    pub url: Option<String>,
    pub env: Option<String>,
    pub working_dir: Option<String>,
    pub enabled: i64,
    pub auto_connect: i64,
    pub permission: String,
    pub config: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Agent {
    pub id: String,
    pub name: String,
    pub mode: String,
    pub description: Option<String>,
    pub system_prompt: Option<String>,
    pub max_iterations: i64,
    pub max_tokens: Option<i64>,
    pub temperature: Option<f64>,
    pub model_id: Option<String>,
    pub provider_id: Option<String>,
    pub permission: String,
    pub tools: Option<String>,
    pub enabled: i64,
    pub config: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ToolExecution {
    pub id: String,
    pub conversation_id: Option<String>,
    pub message_id: Option<String>,
    pub tool_name: String,
    pub server_id: Option<String>,
    pub args: Option<String>,
    pub result: Option<String>,
    pub status: String,
    pub duration_ms: Option<i64>,
    pub error: Option<String>,
    pub started_at: String,
    pub finished_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageStatistics {
    pub id: String,
    pub provider_id: Option<String>,
    pub model_id: Option<String>,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub total_tokens: i64,
    pub requests: i64,
    pub date: String,
    pub created_at: String,
}