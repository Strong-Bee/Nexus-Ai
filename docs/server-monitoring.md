# Local HTTP API & Monitoring (Phase 7)

## Local HTTP server (Axum)

Optional OpenAI-compatible API server, **disabled by default**, bound to
`127.0.0.1` only.

- Module: `src-tauri/src/server/mod.rs` (`HttpServer` in `AppState.http`).
- Endpoints (proxied to the local inference server):
  - `GET /health`
  - `GET /v1/models`
  - `POST /v1/chat/completions` (streaming passthrough)
  - `POST /v1/completions`
- Optional bearer auth (`api.server.require_auth` + `api.server.api_key`).
- CORS enabled for local use.
- Start/stop: `start_http_server` / `stop_http_server`; status via
  `http_server_status`. Auto-starts on launch when `api.server.enabled = true`
  (`startup::maybe_start_http`).
- Default port `8081` (`api.server.port`).

## Monitoring

- Module: `src-tauri/src/monitoring/mod.rs` using `sysinfo` (CPU %, used/total
  RAM, core count, process count).
- Command `system_stats` combines: system stats, inference server status,
  generation snapshot (running, tokens), and HTTP server status.
- UI: **Monitor** page (`features/monitor/MonitorPage.tsx`) polls every 2s and
  shows CPU/RAM gauges, inference server state, local API server (with start/
  stop + endpoint list) and inference activity.
- Lightweight polling (2s) keeps overhead minimal; no background threads.