//! Inference commands: start/stop server, chat streaming, cancellation.

use std::path::PathBuf;
use tauri::State;

use crate::core::{AppError, AppResult, AppState};
use crate::inference::client::ChatMessage;
use crate::inference::InferenceConfig;

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatSendPayload {
    pub conversation_id: String,
    pub message: String,
    /// Message history (role/content pairs) to send with the request.
    pub history: Option<Vec<HistoryMessage>>,
    pub model: Option<String>,
    pub temperature: Option<f64>,
    pub top_p: Option<f64>,
    /// Optional system prompt from a selected custom agent (role/persona).
    pub system_prompt: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryMessage {
    pub role: String,
    pub content: String,
}

/// Start the llama-server (auto-detect executable) using settings for
/// host/port and, optionally, a model path.
#[tauri::command]
pub async fn inference_server_start(
    state: State<'_, AppState>,
    model_path: Option<String>,
    port: Option<u16>,
) -> AppResult<serde_json::Value> {
    let mut cfg = crate::inference::ServerConfig::default();
    if let Some(host) = state.get_setting("llama.server.host").await {
        cfg.host = host;
    }
    if let Some(p) = port {
        cfg.port = p;
    } else if let Some(p) = state.get_setting("llama.server.port").await {
        if let Ok(p) = p.parse::<u16>() {
            cfg.port = p;
        }
    }
    if let Some(exec) = state.get_setting("llama.server.executable").await {
        if !exec.trim().is_empty() {
            cfg.executable = Some(PathBuf::from(exec));
        }
    }
    if let Some(mp) = model_path {
        cfg.model_path = Some(PathBuf::from(mp));
    }

    let exe = crate::inference::server::LlamaServer::detect_executable(&cfg).await;
    let Some(exe) = exe else {
        return Err(AppError::invalid(
            "llama-server executable not found. Install llama.cpp from github.com/ggml-org/llama.cpp and make llama-server on PATH, then try again.",
        ));
    };

    let port = state.llama.start(&cfg, exe).await?;
    Ok(serde_json::json!({ "started": true, "port": port }))
}

/// Stop the inference server.
#[tauri::command]
pub async fn inference_server_stop(state: State<'_, AppState>) -> AppResult<()> {
    state.llama.stop().await
}

/// Inference server + generation status.
#[tauri::command]
pub async fn inference_status(state: State<'_, AppState>) -> AppResult<serde_json::Value> {
    let status = state.llama.status();
    let snapshot = state.inference.snapshot();
    Ok(serde_json::json!({ "server": status, "generation": snapshot }))
}

/// Cancel any active generation.
#[tauri::command]
pub async fn chat_stop(state: State<'_, AppState>) -> AppResult<()> {
    state.inference.cancel();
    Ok(())
}

/// Start a streaming chat completion against the configured local server.
///
/// The assistant text is emitted incrementally to the `inference://token`
/// event; completion/cancellation to `inference://done`. Tokens are also
/// persisted to the `messages` table on finish.
#[tauri::command]
pub async fn chat_send(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    payload: ChatSendPayload,
) -> AppResult<serde_json::Value> {
    if state.inference.is_active() {
        return Err(AppError::invalid("another generation is already running"));
    }

    // Ensure a conversation exists.
    let conv_id = payload.conversation_id.clone();
    let conv_id_for_task = conv_id.clone();

    // Resolve model + settings.
    let model_name = payload.model.clone().unwrap_or_default();
    let host = state.get_setting("llama.server.host").await.unwrap_or_else(|| "127.0.0.1".into());
    let port: u16 = state
        .get_setting("llama.server.port")
        .await
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let api_key = state.get_setting("llama.server.api_key").await;

    let cfg = InferenceConfig {
        base_url: format!("http://{host}:{port}/v1"),
        model: if model_name.is_empty() { None } else { Some(model_name) },
        api_key,
        temperature: payload.temperature,
        top_p: payload.top_p,
        max_tokens: None,
    };

    // Build history: system prompt (if any) + prior messages + the new user message.
    let mut history: Vec<ChatMessage> = Vec::new();
    if let Some(system) = payload.system_prompt.as_ref() {
        if !system.trim().is_empty() {
            history.push(ChatMessage {
                role: "system".into(),
                content: system.clone(),
            });
        }
    }
    for m in payload.history.unwrap_or_default().iter() {
        history.push(ChatMessage {
            role: m.role.clone(),
            content: m.content.clone(),
        });
    }
    history.push(ChatMessage {
        role: "user".into(),
        content: payload.message.clone(),
    });

    // Background task streams to the frontend; the command returns immediately.
    let inference = state.inference.clone();
    let db = state.db.clone();
    let text_msg = payload.message.clone();
    let model_used = cfg.model.clone().unwrap_or_else(|| "local".into());

    tauri::async_runtime::spawn(async move {
        let conv_stream_id = conv_id_for_task.clone();
        let _ = inference
            .stream_chat(
                &app,
                &conv_stream_id,
                cfg,
                history,
                |_full| {
                    // Optional per-token throttle hook (none needed).
                },
                move |full, err| {
                    // Persist assistant message on completion.
                    let id = crate::core::next_id();
                    let content = full.clone();
                    let error = err.clone();
                    let db2 = db.clone();
                    let conv_for_save = conv_id_for_task.clone();
                    tauri::async_runtime::spawn(async move {
                        let _ = sqlx::query(
                            "INSERT INTO messages (id, conversation_id, role, content, model, provider, error)
                             VALUES (?, ?, ?, ?, ?, ?, ?)",
                        )
                        .bind(&id)
                        .bind(&conv_for_save)
                        .bind("assistant")
                        .bind(&content)
                        .bind(&model_used)
                        .bind("local")
                        .bind(&error)
                        .execute(&db2)
                        .await;
                        let _ = sqlx::query(
                            "UPDATE conversations SET updated_at = CURRENT_TIMESTAMP WHERE id = ?",
                        )
                        .bind(&conv_for_save)
                        .execute(&db2)
                        .await;
                    });
                },
            )
            .await;
    });

    Ok(serde_json::json!({
        "started": true,
        "conversationId": conv_id,
        "userMessage": text_msg,
    }))
}