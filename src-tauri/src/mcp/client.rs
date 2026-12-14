//! MCP STDIO transport: JSON-RPC 2.0 over a child process's stdin/stdout.
//!
//! MCP stdio uses newline-delimited JSON messages. A background task reads
//! stdout and dispatches responses to pending requests by id.

use std::collections::HashMap;
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, Command};
use tokio::sync::{oneshot, Mutex};

use crate::core::{AppError, AppResult};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

pub struct StdioSession {
    child: Mutex<Child>,
    stdin: Mutex<ChildStdin>,
    pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value, String>>>>>,
    next_id: AtomicU64,
    pub server_info: Mutex<Value>,
}

impl StdioSession {
    pub async fn spawn(
        command: &str,
        args: &[String],
        env: &HashMap<String, String>,
        working_dir: Option<&str>,
    ) -> AppResult<Self> {
        let mut cmd = Command::new(command);
        #[cfg(windows)]
        {
            // Avoid a console window for stdio MCP servers (node/python/...).
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        cmd.args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        for (k, v) in env {
            cmd.env(k, v);
        }
        if let Some(dir) = working_dir {
            if !dir.trim().is_empty() {
                cmd.current_dir(dir);
            }
        }

        let mut child = cmd
            .spawn()
            .map_err(|e| AppError::invalid(format!("failed to spawn MCP server '{command}': {e}")))?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| AppError::Internal("MCP server stdin unavailable".into()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| AppError::Internal("MCP server stdout unavailable".into()))?;

        let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value, String>>>>> =
            Arc::new(Mutex::new(HashMap::new()));

        let pending_reader = pending.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(stdout).lines();
            loop {
                match lines.next_line().await {
                    Ok(Some(line)) => {
                        let line = line.trim();
                        if line.is_empty() {
                            continue;
                        }
                        if let Ok(msg) = serde_json::from_str::<Value>(line) {
                            if let Some(id) = msg.get("id").and_then(|v| v.as_u64()) {
                                if let Some(tx) = pending_reader.lock().await.remove(&id) {
                                    let _ = tx.send(Ok(msg));
                                }
                            }
                            // notifications (no id) are ignored for now
                        }
                    }
                    Ok(None) => break, // EOF
                    Err(_) => break,
                }
            }
            // Fail any remaining pending requests.
            let mut map = pending_reader.lock().await;
            for (_, tx) in map.drain() {
                let _ = tx.send(Err("MCP server closed the connection".to_string()));
            }
        });

        Ok(Self {
            child: Mutex::new(child),
            stdin: Mutex::new(stdin),
            pending,
            next_id: AtomicU64::new(0),
            server_info: Mutex::new(Value::Null),
        })
    }

    /// Send a JSON-RPC request and await the response.
    pub async fn request(&self, method: &str, params: Value) -> AppResult<Value> {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst) + 1;
        let (tx, rx) = oneshot::channel();
        self.pending.lock().await.insert(id, tx);

        let msg = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        let mut line = serde_json::to_string(&msg)
            .map_err(|e| AppError::Internal(format!("serialize error: {e}")))?;
        line.push('\n');
        {
            let mut stdin = self.stdin.lock().await;
            stdin
                .write_all(line.as_bytes())
                .await
                .map_err(|e| AppError::Internal(format!("MCP write error: {e}")))?;
            stdin
                .flush()
                .await
                .map_err(|e| AppError::Internal(format!("MCP flush error: {e}")))?;
        }

        match tokio::time::timeout(REQUEST_TIMEOUT, rx).await {
            Ok(Ok(Ok(response))) => {
                if let Some(err) = response.get("error") {
                    return Err(AppError::Internal(format!("MCP error: {err}")));
                }
                Ok(response.get("result").cloned().unwrap_or(Value::Null))
            }
            Ok(Ok(Err(e))) => Err(AppError::Internal(e)),
            Ok(Err(_)) => Err(AppError::Internal("MCP response channel closed".into())),
            Err(_) => Err(AppError::Internal(format!(
                "MCP request '{method}' timed out"
            ))),
        }
    }

    /// Send a JSON-RPC notification (no response expected).
    pub async fn notify(&self, method: &str, params: Value) -> AppResult<()> {
        let msg = json!({ "jsonrpc": "2.0", "method": method, "params": params });
        let mut line = serde_json::to_string(&msg)
            .map_err(|e| AppError::Internal(format!("serialize error: {e}")))?;
        line.push('\n');
        let mut stdin = self.stdin.lock().await;
        stdin
            .write_all(line.as_bytes())
            .await
            .map_err(|e| AppError::Internal(format!("MCP write error: {e}")))?;
        stdin
            .flush()
            .await
            .map_err(|e| AppError::Internal(format!("MCP flush error: {e}")))?;
        Ok(())
    }

    /// Perform the MCP initialize handshake.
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
        *self.server_info.lock().await = result
            .get("serverInfo")
            .cloned()
            .unwrap_or(Value::Null);
        let _ = self.notify("notifications/initialized", json!({})).await;
        Ok(result)
    }

    pub async fn shutdown(&self) {
        let mut child = self.child.lock().await;
        let _ = child.kill().await;
    }
}