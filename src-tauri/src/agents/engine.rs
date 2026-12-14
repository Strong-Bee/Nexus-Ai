//! Constrained JSON tool-calling agent loop.

use std::time::Instant;

use serde_json::{json, Value};
use tauri::Emitter;

use crate::core::{AppError, AppResult, AppState};
use crate::database::repo;
use crate::inference::client::{ChatClient, ChatMessage, ChatRequest};

#[derive(Debug, Clone)]
pub struct AgentRunConfig {
    pub base_url: String,
    pub api_key: Option<String>,
    pub model: Option<String>,
    pub system_prompt: Option<String>,
    pub max_iterations: i64,
    pub auto_approve: bool,
}

/// Parse a constrained tool-call object from the model output.
/// Accepts optional ```json fences. Returns (tool, arguments).
pub fn parse_tool_call(text: &str) -> Option<(String, Value)> {
    let mut t = text.trim();
    if let Some(rest) = t.strip_prefix("```json") {
        t = rest;
    } else if let Some(rest) = t.strip_prefix("```") {
        t = rest;
    }
    if let Some(rest) = t.strip_suffix("```") {
        t = rest;
    }
    let t = t.trim();
    let v: Value = serde_json::from_str(t).ok()?;
    let tool = v.get("tool").and_then(|x| x.as_str())?.trim();
    if tool.is_empty() {
        return None;
    }
    let args = v.get("arguments").cloned().unwrap_or_else(|| json!({}));
    Some((tool.to_string(), args))
}

fn tool_name(tool: &Value) -> Option<&str> {
    tool.get("name").and_then(|v| v.as_str())
}

/// Run the agent loop. Emits `agent://step` per tool call and `agent://done`
/// (or `agent://error`) when finished. Returns the final answer text.
pub async fn run(
    app: &tauri::AppHandle,
    state: &AppState,
    conversation_id: &str,
    user_message: &str,
    history: Vec<ChatMessage>,
    cfg: AgentRunConfig,
) -> AppResult<String> {
    // Gather tools from connected servers, filtered by permission.
    let all_tools = state.mcp.connected_tools().await;
    let mut allowed: Vec<(String, Value)> = Vec::new();
    for (server_id, tool) in all_tools {
        let permission = repo::get_mcp_server(&state.db, &server_id)
            .await
            .map(|s| s.permission)
            .unwrap_or_else(|_| "ask".into());
        let include = permission == "allow" || (permission == "ask" && cfg.auto_approve);
        if include {
            allowed.push((server_id, tool));
        }
    }

    let mut tool_desc = String::new();
    for (_, tool) in &allowed {
        let name = tool_name(tool).unwrap_or("?");
        let desc = tool.get("description").and_then(|v| v.as_str()).unwrap_or("");
        tool_desc.push_str(&format!("- {name}: {desc}\n"));
    }
    let available: Vec<String> = allowed
        .iter()
        .filter_map(|(_, t)| tool_name(t).map(String::from))
        .collect();

    let base_prompt = cfg
        .system_prompt
        .clone()
        .unwrap_or_else(|| "You are a capable autonomous agent.".to_string());
    let system = format!(
        "{base}\n\nYou can use tools. Available tools:\n{tools}\n\
When you need a tool, reply with ONLY a single-line JSON object: \
{{\"tool\":\"<name>\",\"arguments\":{{...}}}}. \
After you receive the tool result, keep going. \
When finished, reply with the final answer only (no JSON).",
        base = base_prompt,
        tools = if tool_desc.is_empty() { "(none)".to_string() } else { tool_desc },
    );

    let mut messages: Vec<ChatMessage> = vec![ChatMessage {
        role: "system".into(),
        content: system,
    }];
    for m in history {
        if m.role == "user" || m.role == "assistant" {
            messages.push(m);
        }
    }
    messages.push(ChatMessage {
        role: "user".into(),
        content: user_message.to_string(),
    });

    let client = ChatClient::new(&cfg.base_url, cfg.api_key.clone());
    let max = cfg.max_iterations.clamp(1, 25) as usize;

    for step in 0..max {
        let request = ChatRequest {
            model: cfg.model.clone(),
            messages: messages.clone(),
            temperature: None,
            top_p: None,
            max_tokens: None,
            stream: false,
            extra: Default::default(),
        };
        let text = client.complete_text(request).await?;

        let Some((tool, args)) = parse_tool_call(&text) else {
            // Final answer.
            let _ = app.emit(
                "agent://done",
                json!({ "conversationId": conversation_id, "content": text, "steps": step }),
            );
            return Ok(text);
        };

        if !available.contains(&tool) {
            messages.push(ChatMessage { role: "assistant".into(), content: text });
            messages.push(ChatMessage {
                role: "user".into(),
                content: format!("Tool '{tool}' is not available. Choose from: {}.", available.join(", ")),
            });
            continue;
        }

        let server_id = allowed
            .iter()
            .find(|(_, t)| tool_name(t) == Some(tool.as_str()))
            .map(|(s, _)| s.clone())
            .ok_or_else(|| AppError::Internal("tool server not found".into()))?;

        let _ = app.emit(
            "agent://step",
            json!({ "conversationId": conversation_id, "step": step + 1, "tool": tool, "arguments": args }),
        );

        let exec_id = crate::core::next_id();
        let _ = repo::record_tool_execution(
            &state.db,
            &exec_id,
            Some(conversation_id),
            None,
            &tool,
            Some(&server_id),
            Some(&args.to_string()),
            "running",
        )
        .await;

        let started = Instant::now();
        let result = state.mcp.call_tool(&server_id, &tool, args.clone()).await;
        let duration = started.elapsed().as_millis() as i64;
        let result_text = match &result {
            Ok(v) => v.to_string(),
            Err(e) => format!("error: {e}"),
        };
        let _ = sqlx::query(
            "UPDATE tool_executions SET status=?, result=?, error=?, duration_ms=?, finished_at=CURRENT_TIMESTAMP WHERE id=?",
        )
        .bind(if result.is_ok() { "success" } else { "error" })
        .bind(&result_text)
        .bind(result.as_ref().err().map(|e| e.to_string()))
        .bind(duration)
        .bind(&exec_id)
        .execute(&state.db)
        .await;

        messages.push(ChatMessage { role: "assistant".into(), content: text });
        messages.push(ChatMessage {
            role: "user".into(),
            content: format!("Tool result for {tool}: {result_text}"),
        });
    }

    let _ = app.emit(
        "agent://error",
        json!({ "conversationId": conversation_id, "error": "reached maximum iterations" }),
    );
    Err(AppError::Internal("agent reached maximum iterations".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plain_tool_call() {
        let (tool, args) = parse_tool_call(r#"{"tool":"echo","arguments":{"text":"hi"}}"#).unwrap();
        assert_eq!(tool, "echo");
        assert_eq!(args["text"], json!("hi"));
    }

    #[test]
    fn parses_fenced_tool_call() {
        let text = "```json\n{\"tool\":\"add\",\"arguments\":{\"a\":1,\"b\":2}}\n```";
        let (tool, args) = parse_tool_call(text).unwrap();
        assert_eq!(tool, "add");
        assert_eq!(args["a"], json!(1));
    }

    #[test]
    fn returns_none_for_final_text() {
        assert!(parse_tool_call("Here is the answer: 42").is_none());
    }

    #[test]
    fn returns_none_for_json_without_tool() {
        assert!(parse_tool_call(r#"{"answer":42}"#).is_none());
    }

    #[test]
    fn defaults_arguments_to_object() {
        let (tool, args) = parse_tool_call(r#"{"tool":"ping"}"#).unwrap();
        assert_eq!(tool, "ping");
        assert!(args.is_object());
    }
}