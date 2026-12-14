//! Inference runner: streams assistant output to the frontend via Tauri events.
//!
//! One active generation at a time. A cancellation token aborts streaming so
//! the user's "Stop" button works immediately.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use tauri::Emitter;
use tokio::sync::Mutex;

use super::client::{ChatClient, ChatMessage, ChatRequest, StreamEvent};
use crate::core::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InferenceConfig {
    pub base_url: String,
    pub model: Option<String>,
    pub api_key: Option<String>,
    pub temperature: Option<f64>,
    pub top_p: Option<f64>,
    pub max_tokens: Option<u32>,
}

/// Per-generation state exposed to the frontend.
#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GenerationState {
    pub running: bool,
    pub conversation_id: Option<String>,
    pub model: Option<String>,
    /// tokens streamed so far in this generation
    pub tokens: u64,
    /// time the last token arrived (unix seconds), 0 when none
    pub last_token_at: u64,
    pub started_at: u64,
    pub finished: bool,
    pub error: Option<String>,
}

pub struct InferenceManager {
    active: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
    tokens: Arc<AtomicU64>,
    last_token_at: AtomicU64,
    started_at: AtomicU64,
    state_mutex: Mutex<()>,
}

impl Default for InferenceManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Struct that releases the active-generation flag when dropped, so any early
/// return (or panic) can never leave the manager stuck in "generating".
struct ActiveGuard<'a>(&'a InferenceManager);

impl Drop for ActiveGuard<'_> {
    fn drop(&mut self) {
        self.0.release();
    }
}

impl InferenceManager {
    pub fn new() -> Self {
        Self {
            active: Arc::new(AtomicBool::new(false)),
            cancel: Arc::new(AtomicBool::new(false)),
            tokens: Arc::new(AtomicU64::new(0)),
            last_token_at: AtomicU64::new(0),
            started_at: AtomicU64::new(0),
            state_mutex: Mutex::new(()),
        }
    }

    pub fn is_active(&self) -> bool {
        self.active.load(Ordering::SeqCst)
    }

    /// Snapshot for the frontend status panel.
    pub fn snapshot(&self) -> GenerationState {
        GenerationState {
            running: self.is_active(),
            conversation_id: None,
            model: None,
            tokens: self.tokens.load(Ordering::SeqCst),
            last_token_at: self.last_token_at.load(Ordering::SeqCst),
            started_at: self.started_at.load(Ordering::SeqCst),
            finished: false,
            error: None,
        }
    }

    /// Cancel the active generation (set the flag; stream loop checks it).
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }

    /// Non-blocking claim: returns false when another generation is running.
    pub fn try_acquire(&self, _conversation_id: &str) -> bool {
        self.active
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    }

    pub fn release(&self) {
        self.active.store(false, Ordering::SeqCst);
        self.cancel.store(false, Ordering::SeqCst);
    }

    /// Run a streaming chat completion to completion, emitting `inference://token`
    /// and `inference://done` events on the Tauri app handle.
    ///
    /// `on_token` receives the accumulated text (so a client can persist or
    /// throttle UI updates); the event itself carries `{ text, tokens }`.
    pub async fn stream_chat<F>(
        &self,
        app: &tauri::AppHandle,
        conv_id: &str,
        message_id: &str,
        cfg: InferenceConfig,
        history: Vec<ChatMessage>,
        mut on_token: F,
        on_done: impl FnOnce(String, Option<String>),
    ) -> AppResult<String>
    where
        F: FnMut(&str),
    {
        let guard = self.state_mutex.lock().await;
        if !self.try_acquire(conv_id) {
            return Err(AppError::Internal("another generation is already running".into()));
        }
        // Release the flag on every exit path (error, cancellation or panic).
        let _active = ActiveGuard(self);

        let client = ChatClient::new(&cfg.base_url, cfg.api_key.clone());
        let cancel_flag = self.cancel.clone();
        let tokens_counter = self.tokens.clone();
        let last_at = &self.last_token_at;

        let request = ChatRequest {
            model: cfg.model.clone(),
            messages: history,
            temperature: cfg.temperature,
            top_p: cfg.top_p,
            max_tokens: cfg.max_tokens,
            stream: true,
            extra: HashMap::new(),
        };

        self.tokens.store(0, Ordering::SeqCst);
        self.started_at
            .store(now_secs(), Ordering::SeqCst);
        self.last_token_at.store(0, Ordering::SeqCst);

        let mut full = String::new();
        let mut final_usage: Option<String> = None;
        let mut finished = false;
        let mut err: Option<String> = None;

        // A failed connection (server down/loading, HTTP error) must still emit
        // `done` and release the flag, so the next message can be sent.
        match client.chat(request).await {
            Ok(mut stream) => {
                while let Some(frame) = stream.next().await {
                    // honor cancellation
                    if cancel_flag.load(Ordering::SeqCst) {
                        finished = true;
                        break;
                    }
                    match frame {
                        Ok(StreamEvent::Token(tok)) => {
                            full.push_str(&tok);
                            tokens_counter.fetch_add(1, Ordering::SeqCst);
                            last_at.store(now_secs(), Ordering::SeqCst);
                            // Emit token event.
                            let _ = app.emit(
                                "inference://token",
                                serde_json::json!({
                                    "conversationId": conv_id,
                                    "text": full,
                                    "tokens": tokens_counter.load(Ordering::SeqCst),
                                }),
                            );
                            on_token(&full);
                        }
                        Ok(StreamEvent::Usage(u)) => {
                            final_usage = Some(u.to_string());
                        }
                        Ok(StreamEvent::Raw(_)) | Ok(StreamEvent::Done(_)) => {}
                        Err(e) => {
                            err = Some(e.to_string());
                            break;
                        }
                    }
                }
            }
            Err(e) => {
                err = Some(e.to_string());
            }
        }

        let _ = app.emit(
            "inference://done",
            serde_json::json!({
                "conversationId": conv_id,
                "messageId": message_id,
                "finished": finished,
                "cancelled": cancel_flag.load(Ordering::SeqCst),
                "error": err,
                "usage": final_usage,
            }),
        );

        drop(guard);

        on_done(full.clone(), err.clone());

        if let Some(e) = err {
            return Err(AppError::Internal(e));
        }
        Ok(full)
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}