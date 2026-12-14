//! Managed llama-server process lifecycle.
//!
//! `LlamaServer` locates the `llama-server` executable (setting → PATH →
//! common locations), spawns it on a configurable host/port, monitors its
//! health via the OpenAI-compatible `/health` endpoint, and kills orphaned
//! processes on drop.

use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::process::{Child, Command};
use tokio::sync::Mutex;

use crate::core::{AppError, AppResult};

/// Windows-only executable name is `llama-server.exe`; elsewhere `llama-server`.
#[cfg(windows)]
const SERVER_EXE: [&str; 2] = ["llama-server.exe", "llama-server"];
#[cfg(not(windows))]
const SERVER_EXE: [&str; 1] = ["llama-server"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum ServerStatus {
    Stopped,
    Starting,
    Running { pid: u32, port: u16 },
    Error(String),
}

/// Container we manage once running.
pub struct RunningServer {
    pub child: Child,
    pub pid: u32,
    pub port: u16,
    pub model_path: Option<PathBuf>,
    pub stop_flag: Arc<AtomicBool>,
}

/// Managed inference server state (guarded by a mutex since commands are async).
pub struct LlamaServer {
    inner: Mutex<Option<RunningServer>>,
    status: tokio::sync::watch::Sender<ServerStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub model_path: Option<PathBuf>,
    pub gpu_layers: Option<i64>,
    pub cpu_threads: Option<i64>,
    pub context_size: i64,
    pub batch_size: Option<i64>,
    pub executable: Option<PathBuf>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".into(),
            port: 8080,
            model_path: None,
            gpu_layers: Some(-1),
            cpu_threads: None,
            context_size: 8192,
            batch_size: Some(512),
            executable: None,
        }
    }
}

impl LlamaServer {
    pub fn new() -> Self {
        let (sender, _) = tokio::sync::watch::channel(ServerStatus::Stopped);
        Self {
            inner: Mutex::new(None),
            status: sender,
        }
    }

    pub fn status(&self) -> ServerStatus {
        self.status.borrow().clone()
    }

    /// True while a server process is alive.
    pub async fn is_running(&self) -> bool {
        matches!(self.status(), ServerStatus::Running { .. })
    }

    /// Locate the llama-server executable:
    /// 1. explicit path from config,
    /// 2. plain `llama-server`/`.exe` on PATH,
    /// 3. common install dirs (`~/.llama`, `%LOCALAPPDATA%`, sibling of exe).
    pub async fn detect_executable(cfg: &ServerConfig) -> Option<PathBuf> {
        // 1) explicit
        if let Some(exe) = &cfg.executable {
            if exe.is_file() {
                return Some(exe.clone());
            }
        }

        let candidates = candidates();
        for cand in candidates {
            if cand.is_file() {
                return Some(cand);
            }
        }

        // 2) PATH lookup
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            if let Ok(found) = std::process::Command::new("where")
                .arg("llama-server.exe")
                .creation_flags(0x0800_0000)
                .output()
            {
                if found.status.success() {
                    let path = String::from_utf8_lossy(&found.stdout);
                    if let Some(first) = path.lines().next() {
                        let p = PathBuf::from(first.trim());
                        if p.is_file() {
                            return Some(p);
                        }
                    }
                }
            }
        }
        #[cfg(not(windows))]
        if let Ok(found) = std::process::Command::new("which")
            .arg("llama-server")
            .output()
        {
            if found.status.success() {
                let path = String::from_utf8_lossy(&found.stdout);
                if let Some(first) = path.lines().next() {
                    let p = PathBuf::from(first.trim());
                    if p.is_file() {
                        return Some(p);
                    }
                }
            }
        }

        None
    }

    /// Start the server with `cfg`. Returns the chosen port.
    /// If a server is already running with a different model (or port), it is
    /// stopped first so that loading another model actually switches it.
    pub async fn start(&self, cfg: &ServerConfig, exe: PathBuf) -> AppResult<u16> {
        let mut guard = self.inner.lock().await;
        if let Some(running) = guard.as_ref() {
            let same_target = running.model_path == cfg.model_path && running.port == cfg.port;
            if same_target {
                // Already running the requested model — nothing to do.
                return Ok(cfg.port);
            }
            // Different model/port: tear down the current server first.
            if let Some(running) = guard.take() {
                running.stop_flag.store(true, Ordering::SeqCst);
                self.kill_child(running).await;
            }
            self.status.send_replace(ServerStatus::Stopped);
        }

        if let Some(model) = &cfg.model_path {
            if !model.is_file() {
                return Err(AppError::InvalidArgument(format!(
                    "model file not found: {}",
                    model.display()
                )));
            }
        }

        // Refuse to start when something else already serves this port: a stale
        // llama-server would answer the health check and we would report success
        // while our own child fails to bind.
        let health_url = format!("http://{}:{}/health", cfg.host, cfg.port);
        if http_get_ok(&health_url).await {
            return Err(AppError::InvalidArgument(format!(
                "port {} is already in use by another llama-server. Stop that process or choose a different port in Settings → Model settings.",
                cfg.port
            )));
        }

        self.status.send_replace(ServerStatus::Starting);

        let mut cmd = Command::new(&exe);
        #[cfg(windows)]
        {
            // Do not open a console window when the GUI app spawns the server.
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        cmd.arg("--host")
            .arg(&cfg.host)
            .arg("--port")
            .arg(cfg.port.to_string())
            .arg("--ctx-size")
            .arg(cfg.context_size.to_string())
            .arg("--batch-size")
            .arg(cfg.batch_size.unwrap_or(512).to_string())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        if let Some(model) = &cfg.model_path {
            cmd.arg("-m").arg(model);
        }
        if let Some(layers) = cfg.gpu_layers {
            if layers >= 0 {
                cmd.arg("--n-gpu-layers").arg(layers.to_string());
            }
        }
        if let Some(threads) = cfg.cpu_threads {
            if threads > 0 {
                cmd.arg("--threads").arg(threads.to_string());
            }
        }

        let child = cmd.spawn().map_err(|e| {
            AppError::InvalidArgument(format!(
                "failed to launch llama-server ({}): {e}",
                exe.display()
            ))
        })?;
        let pid = child
            .id()
            .ok_or_else(|| AppError::Internal("failed to read child pid".into()))?;

        let stop_flag = Arc::new(AtomicBool::new(false));
        let port = cfg.port;

        *guard = Some(RunningServer {
            child,
            pid,
            port,
            model_path: cfg.model_path.clone(),
            stop_flag,
        });
        // Release the lock while waiting so `stop`/status remain usable.
        drop(guard);

        // Wait for the server to accept requests (or fail fast if it exits).
        let models_url = format!("http://{}:{}/v1/models", cfg.host, cfg.port);
        let deadline = tokio::time::Instant::now() + Duration::from_secs(120);
        loop {
            // `/health` alone can be green before the model is loaded; require a
            // non-empty model list so the first chat request does not hit a 503.
            if http_get_ok(&health_url).await && http_models_ready(&models_url).await {
                break;
            }

            // Did the child exit early (e.g. bad model file)?
            {
                let mut guard = self.inner.lock().await;
                if let Some(running) = guard.as_mut() {
                    if running.pid == pid {
                        if let Ok(Some(status)) = running.child.try_wait() {
                            let _ = guard.take();
                            let msg = format!("llama-server exited during startup ({status})");
                            self.status.send_replace(ServerStatus::Error(msg.clone()));
                            return Err(AppError::Internal(msg));
                        }
                    }
                } else {
                    // Someone stopped it while we were waiting.
                    return Ok(port);
                }
            }

            if tokio::time::Instant::now() >= deadline {
                self.stop().await?;
                let msg = "llama-server did not become ready within 120s".to_string();
                self.status.send_replace(ServerStatus::Error(msg.clone()));
                return Err(AppError::Internal(msg));
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }

        if matches!(self.status(), ServerStatus::Starting) {
            self.status
                .send_replace(ServerStatus::Running { pid, port });
        }

        Ok(port)
    }

    /// Stop the running server (graceful kill). No error when not running.
    pub async fn stop(&self) -> AppResult<()> {
        let mut guard = self.inner.lock().await;
        if let Some(running) = guard.take() {
            running.stop_flag.store(true, Ordering::SeqCst);
            self.kill_child(running).await;
        }
        self.status.send_replace(ServerStatus::Stopped);
        Ok(())
    }

    async fn kill_child(&self, mut running: RunningServer) {
        // Try graceful, then force.
        let _ = running.child.kill().await;
        match tokio::time::timeout(Duration::from_secs(5), running.child.wait()).await {
            Ok(_) => {}
            Err(_) => {
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    let _ = std::process::Command::new("taskkill")
                        .arg("/PID")
                        .arg(running.pid.to_string())
                        .arg("/T")
                        .arg("/F")
                        .creation_flags(0x0800_0000)
                        .output();
                }
            }
        }
    }

    /// Kill any running child on drop (orphan cleanup).
    pub async fn shutdown(&self) {
        self.stop().await.ok();
    }
}

/// Common candidate locations for llama-server.
fn candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();

    if let Ok(home) = std::env::var("HOME") {
        out.push(
            PathBuf::from(&home)
                .join(".llama")
                .join("bin")
                .join(SERVER_EXE[0]),
        );
        out.push(
            PathBuf::from(&home)
                .join("llama.cpp")
                .join("build")
                .join("bin")
                .join(SERVER_EXE[0]),
        );
        out.push(
            PathBuf::from(&home)
                .join("llama.cpp")
                .join("build")
                .join(SERVER_EXE[0]),
        );
    }
    #[cfg(windows)]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            out.push(
                PathBuf::from(&local)
                    .join("llama.cpp")
                    .join("llama-server.exe"),
            );
            out.push(
                PathBuf::from(&local)
                    .join("Programs")
                    .join("llama")
                    .join("llama-server.exe"),
            );
        }
        if let Ok(prog) = std::env::var("ProgramFiles") {
            out.push(
                PathBuf::from(&prog)
                    .join("llama.cpp")
                    .join("llama-server.exe"),
            );
        }
    }
    out
}

/// True when `/v1/models` answers and lists at least one model (server ready).
async fn http_models_ready(url: &str) -> bool {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(3))
        .build()
        .unwrap_or_default();
    match client.get(url).send().await {
        Ok(resp) if resp.status().is_success() => match resp.json::<serde_json::Value>().await {
            Ok(v) => v
                .get("data")
                .and_then(|d| d.as_array())
                .map(|a| !a.is_empty())
                .unwrap_or(false),
            Err(_) => false,
        },
        _ => false,
    }
}

/// Minimal GET to a URL returning true on 2xx/3xx.
async fn http_get_ok(url: &str) -> bool {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(3))
        .build()
        .unwrap_or_default();
    match client.get(url).send().await {
        Ok(resp) => resp.status().is_success(),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_sane() {
        let cfg = ServerConfig::default();
        assert_eq!(cfg.host, "127.0.0.1");
        assert_eq!(cfg.port, 8080);
        assert_eq!(cfg.context_size, 8192);
        assert!(cfg.gpu_layers.is_some());
    }

    #[test]
    fn status_channel_starts_stopped() {
        let server = LlamaServer::new();
        assert_eq!(server.status(), ServerStatus::Stopped);
    }
}
