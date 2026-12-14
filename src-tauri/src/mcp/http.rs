//! MCP Streamable HTTP transport: JSON-RPC 2.0 over HTTP POST.
//!
//! Supports JSON responses and SSE (`text/event-stream`) responses.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde_json::{json, Value};
use tokio::sync::Mutex;

use crate::core::{AppError, AppResult};

pub struct HttpSession {
    url: String,
    client: reqwest::Client,
    next_id: AtomicU64,
    pub server_info: Mutex<Value>,
}

impl HttpSession {
    pub fn new(url: &str) -> Self {
        Self {
            url: url.trim().to_string(),
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(30))
                .build()
                .unwrap_or_default(),
            next_id: AtomicU64::new(0),
            server_info: Mutex::new(Value::Null),
        }
    }

    pub async fn request(&self, method: &str, params: Value) -> AppResult<Value> {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst) + 1;
        let msg = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });

        let resp = self
            .client
            .post(&self.url)
            .header("accept", "application/json, text/event-stream")
            .header("content-type", "application/json")
            .json(&msg)
            .send()
            .await
            .map_err(|e| AppError::Internal(format!("MCP HTTP request failed: {e}")))?;

        if !resp.status().is_success() {
            return Err(AppError::Internal(format!(
                "MCP HTTP status {}",
                resp.status()
            )));
        }
        let is_sse = resp
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .map(|v| v.contains("text/event-stream"))
            .unwrap_or(false);
        let text = resp
            .text()
            .await
            .map_err(|e| AppError::Internal(format!("MCP HTTP read error: {e}")))?;

        let message = if is_sse {
            parse_sse_for_id(&text, id)
        } else {
            serde_json::from_str::<Value>(&text).ok()
        }
        .ok_or_else(|| AppError::Internal("MCP HTTP: no JSON-RPC response".into()))?;

        if let Some(err) = message.get("error") {
            return Err(AppError::Internal(format!("MCP error: {err}")));
        }
        Ok(message.get("result").cloned().unwrap_or(Value::Null))
    }

    pub async fn notify(&self, method: &str, params: Value) -> AppResult<()> {
        let msg = json!({ "jsonrpc": "2.0", "method": method, "params": params });
        let _ = self
            .client
            .post(&self.url)
            .header("content-type", "application/json")
            .json(&msg)
            .send()
            .await;
        Ok(())
    }

    pub async fn initialize(&self) -> AppResult<Value> {
        let result = self
            .request(
                "initialize",
                json!({
                    "protocolVersion": "2024-11-05",
                    "capabilities": {},
                    "clientInfo": { "name": "nexus-ai", "version": env!("CARGO_PKG_VERSION") }
                }),
            )
            .await?;
        *self.server_info.lock().await = result.get("serverInfo").cloned().unwrap_or(Value::Null);
        let _ = self.notify("notifications/initialized", json!({})).await;
        Ok(result)
    }

    pub async fn shutdown(&self) {
        // Stateless; nothing to close.
    }
}

/// Parse an SSE body and return the JSON-RPC message matching `id`.
fn parse_sse_for_id(text: &str, id: u64) -> Option<Value> {
    let mut last: Option<Value> = None;
    for line in text.lines() {
        let line = line.trim();
        let Some(data) = line.strip_prefix("data:") else {
            continue;
        };
        let data = data.trim();
        if data.is_empty() || data == "[DONE]" {
            continue;
        }
        if let Ok(v) = serde_json::from_str::<Value>(data) {
            if v.get("id").and_then(|x| x.as_u64()) == Some(id) {
                return Some(v);
            }
            last = Some(v);
        }
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sse_matching_id() {
        let body = "event: message\ndata: {\"jsonrpc\":\"2.0\",\"id\":7,\"result\":{\"ok\":true}}\n\n";
        let v = parse_sse_for_id(body, 7).unwrap();
        assert_eq!(v["result"]["ok"], serde_json::json!(true));
    }

    #[test]
    fn parses_sse_falls_back_to_last() {
        let body = "data: {\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n\n";
        assert!(parse_sse_for_id(body, 99).is_some());
    }
}