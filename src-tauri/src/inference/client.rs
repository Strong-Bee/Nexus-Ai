//! OpenAI-compatible chat completions client with SSE streaming support.
//!
//! Works against any OpenAI-compatible endpoint (llama-server, LM Studio,
//! Ollama `/v1`, cloud providers) so Phase 3 can reuse this module.

use std::collections::HashMap;
use std::time::Duration;

use futures_util::StreamExt;
use reqwest::header::{HeaderMap, HeaderValue};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::core::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Default)]
pub struct ChatRequest {
    pub model: Option<String>,
    pub messages: Vec<ChatMessage>,
    pub temperature: Option<f64>,
    pub top_p: Option<f64>,
    pub max_tokens: Option<u32>,
    pub stream: bool,
    pub extra: HashMap<String, serde_json::Value>,
}

impl ChatRequest {
    pub fn user(content: &str) -> Self {
        Self {
            messages: vec![ChatMessage {
                role: "user".into(),
                content: content.into(),
            }],
            ..Default::default()
        }
    }

    fn to_json(&self) -> serde_json::Value {
        let mut m = serde_json::Map::new();
        if let Some(model) = &self.model {
            m.insert("model".into(), json!(model));
        }
        m.insert(
            "messages".into(),
            json!(self.messages
                .iter()
                .map(|msg| serde_json::json!({ "role": msg.role, "content": msg.content }))
                .collect::<Vec<_>>()),
        );
        if let Some(t) = self.temperature {
            m.insert("temperature".into(), json!(t));
        }
        if let Some(t) = self.top_p {
            m.insert("top_p".into(), json!(t));
        }
        if let Some(t) = self.max_tokens {
            m.insert("max_tokens".into(), json!(t));
        }
        m.insert("stream".into(), json!(self.stream));
        for (k, v) in &self.extra {
            m.insert(k.clone(), v.clone());
        }
        serde_json::Value::Object(m)
    }
}

/// One parsed SSE fragment coming from the streaming response.
#[derive(Debug, Clone)]
pub enum StreamEvent {
    /// A delta of assistant text content.
    Token(String),
    /// A full assistant message at end of stream (non-stream fallback).
    Done(serde_json::Value),
    /// A chat completion usage block, if provided.
    Usage(serde_json::Value),
    /// Raw completion chunk (may include role prefix, etc.)
    Raw(serde_json::Value),
}

#[derive(Debug, Clone)]
pub struct ChatClient {
    client: Client,
    base_url: String,
    #[allow(dead_code)] // surfaced for diagnostics in Phase 3 provider management
    api_key: Option<String>,
}

impl ChatClient {
    pub fn new(base_url: &str, api_key: Option<String>) -> Self {
        let mut headers = HeaderMap::new();
        if let Some(key) = &api_key {
            headers.insert(
                reqwest::header::AUTHORIZATION,
                HeaderValue::from_str(&format!("Bearer {key}")).unwrap_or_else(|_| HeaderValue::from_static("")),
            );
        }
        let client = Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(300))
            .build()
            .unwrap_or_default();
        Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key,
        }
    }

    pub fn with_base_url(mut self, url: &str) -> Self {
        self.base_url = url.trim_end_matches('/').to_string();
        self
    }

    /// Post a chat completion. When `req.stream` is true, returns a stream of
    /// SSE-parsed events; otherwise returns a `Done(Raw)` event immediately.
    pub async fn chat(
        &self,
        req: ChatRequest,
    ) -> AppResult<futures_util::stream::BoxStream<'static, AppResult<StreamEvent>>> {
        let url = format!("{}/chat/completions", self.base_url);
        let body = req.to_json();

        let response = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| AppError::Internal(format!("request to {url} failed: {e}")))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            if status.as_u16() == 503 {
                return Err(AppError::Internal(
                    "The model is still loading on the server. Wait a few seconds and try again."
                        .into(),
                ));
            }
            return Err(AppError::Internal(format!(
                "server replied {status}: {}",
                text.chars().take(500).collect::<String>()
            )));
        }

        if !req.stream {
            let json: serde_json::Value = response
                .json()
                .await
                .map_err(|e| AppError::Internal(format!("bad completion JSON: {e}")))?;
            let stream = futures_util::stream::iter(vec![Ok(StreamEvent::Done(json))]).boxed();
            return Ok(stream);
        }

        Ok(stream_chat_completions(response, &self.base_url))
    }

    /// Convenience: quick non-streaming completion returning the full text.
    pub async fn complete_text(&self, req: ChatRequest) -> AppResult<String> {
        let mut req = req;
        req.stream = false;
        let mut stream = self.chat(req).await?;
        while let Some(ev) = stream.next().await {
            let ev = ev?;
            if let StreamEvent::Done(json) = ev {
                return extract_text(&json)
                    .ok_or_else(|| AppError::Internal("no content in completion".into()));
            }
        }
        Err(AppError::Internal("empty completion".into()))
    }
}

/// Build a lazy stream that reads SSE frames from the HTTP response and maps
/// them to `StreamEvent`s. Handles frames split across TCP chunk boundaries
/// via an internal buffer.
fn stream_chat_completions(
    response: reqwest::Response,
    _base_url: &str,
) -> futures_util::stream::BoxStream<'static, AppResult<StreamEvent>> {
    use std::collections::VecDeque;

    futures_util::stream::unfold(
        (response, String::new(), VecDeque::<AppResult<StreamEvent>>::new()),
        |(mut response, mut buffer, mut pending): (
            reqwest::Response,
            String,
            VecDeque<AppResult<StreamEvent>>,
        )| async move {
            loop {
                // Emit events parsed from a previous chunk first.
                if let Some(ev) = pending.pop_front() {
                    return Some((ev, (response, buffer, pending)));
                }

                let chunk = match response.chunk().await {
                    Ok(Some(bytes)) => bytes,
                    Ok(None) => return None, // EOF
                    Err(e) => {
                        return Some((
                            Err(AppError::Internal(format!("stream read error: {e}"))),
                            (response, buffer, pending),
                        ))
                    }
                };

                buffer.push_str(&String::from_utf8_lossy(&chunk));

                // Extract complete frames from the buffer.
                while let Some(sep) = find_frame_separator(&buffer) {
                    let frame: String = buffer[..sep].to_string();
                    buffer.drain(..sep + 2);
                    for ev in parse_sse_frame(&frame) {
                        pending.push_back(ev);
                    }
                }

                // Fall through to emit parsed events from this chunk.
                if let Some(ev) = pending.pop_front() {
                    return Some((ev, (response, buffer, pending)));
                }
            }
        },
    )
    .boxed()
}

/// Find the byte offset of the frame terminator (`\n\n` or `\r\n\r\n`).
fn find_frame_separator(buf: &str) -> Option<usize> {
    if let Some(i) = buf.find("\n\n") {
        return Some(i);
    }
    if let Some(i) = buf.find("\r\n\r\n") {
        return Some(i);
    }
    None
}

/// Parse a single SSE frame (already terminated) into stream events.
fn parse_sse_frame(frame: &str) -> Vec<AppResult<StreamEvent>> {
    let mut out = Vec::new();
    let mut data = String::new();

    for line in frame.lines() {
        let line = line.trim_end_matches('\r');
        if let Some(d) = line.strip_prefix("data:") {
            data.push_str(d.trim_start_matches(' '));
            data.push('\n');
        }
    }

    let data = data.trim_end_matches('\n');
    if data.is_empty() {
        return out;
    }
    if data.trim() == "[DONE]" {
        return out;
    }

    match parse_chat_chunk(data) {
        Ok(Some(ev)) => out.push(Ok(ev)),
        Ok(None) => {}
        Err(e) => out.push(Err(e)),
    }
    out
}

/// Convert a `data:` payload line into a StreamEvent.
fn parse_chat_chunk(data: &str) -> AppResult<Option<StreamEvent>> {
    let data = data.trim().trim_end_matches('\n');
    if data.is_empty() {
        return Ok(None);
    }
    let json: serde_json::Value =
        serde_json::from_str(data).map_err(|e| AppError::Internal(format!("bad SSE JSON: {e}")))?;

    if let Some(choices) = json.get("choices").and_then(|c| c.as_array()) {
        for choice in choices {
            if let Some(delta) = choice.get("delta") {
                if let Some(content) = delta.get("content").and_then(|c| c.as_str()) {
                    if !content.is_empty() {
                        return Ok(Some(StreamEvent::Token(content.to_string())));
                    }
                }
                if delta.get("tool_calls").is_some() {
                    return Ok(Some(StreamEvent::Raw(json.clone())));
                }
            }
            if let Some(text) = choice.get("text").and_then(|c| c.as_str()) {
                if !text.is_empty() {
                    return Ok(Some(StreamEvent::Token(text.to_string())));
                }
            }
        }
    }

    if let Some(usage) = json.get("usage") {
        return Ok(Some(StreamEvent::Usage(usage.clone())));
    }

    if json.get("id").is_some() {
        return Ok(Some(StreamEvent::Raw(json)));
    }

    Ok(None)
}

/// Extract response text from a non-stream chat completion JSON.
pub fn extract_text(json: &serde_json::Value) -> Option<String> {
    json.pointer("/choices/0/message/content")
        .and_then(|v| v.as_str())
        .map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_token_delta() {
        let frame = "data: {\"choices\":[{\"delta\":{\"content\":\"Hello\"}}]}";
        let events = parse_sse_frame(frame);
        assert_eq!(events.len(), 1);
        match &events[0] {
            Ok(StreamEvent::Token(t)) => assert_eq!(t, "Hello"),
            other => panic!("expected token, got {other:?}"),
        }
    }

    #[test]
    fn parses_multiline_data_frame() {
        // SSE allows multiple data lines in one frame; they are concatenated.
        let frame = "data: {\"choices\":[{\"delta\":\ndata: {\"content\":\"Hi\"}}]}";
        let events = parse_sse_frame(frame);
        assert_eq!(events.len(), 1);
        match &events[0] {
            Ok(StreamEvent::Token(t)) => assert_eq!(t, "Hi"),
            other => panic!("expected token, got {other:?}"),
        }
    }

    #[test]
    fn ignores_done_sentinel() {
        assert!(parse_sse_frame("data: [DONE]").is_empty());
    }

    #[test]
    fn ignores_empty_and_comment_frames() {
        assert!(parse_sse_frame("").is_empty());
        assert!(parse_sse_frame(": keep-alive").is_empty());
    }

    #[test]
    fn parses_usage_chunk() {
        let frame = "data: {\"usage\":{\"prompt_tokens\":3,\"completion_tokens\":5}}";
        let events = parse_sse_frame(frame);
        assert_eq!(events.len(), 1);
        assert!(matches!(&events[0], Ok(StreamEvent::Usage(_))));
    }

    #[test]
    fn malformed_json_yields_error() {
        let events = parse_sse_frame("data: {not json}");
        assert_eq!(events.len(), 1);
        assert!(events[0].is_err());
    }

    #[test]
    fn finds_both_frame_separators() {
        assert_eq!(find_frame_separator("a\n\nb"), Some(1));
        assert_eq!(find_frame_separator("a\r\n\r\nb"), Some(1));
        assert_eq!(find_frame_separator("no terminator"), None);
    }

    #[test]
    fn extract_text_reads_message_content() {
        let json = serde_json::json!({
            "choices": [{ "message": { "role": "assistant", "content": "result" } }]
        });
        assert_eq!(extract_text(&json).as_deref(), Some("result"));
    }

    #[test]
    fn request_serializes_stream_flag() {
        let req = ChatRequest::user("hi");
        let json = req.to_json();
        assert_eq!(json["stream"], serde_json::json!(false));
        assert_eq!(json["messages"][0]["role"], "user");
        assert_eq!(json["messages"][0]["content"], "hi");
    }
}