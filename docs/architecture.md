# NEXUS AI Desktop — Architecture

## Overview

```
┌─────────────────────────────────────────────────────────────┐
│                      React Frontend (TypeScript)             │
│  Sidebar │ ChatView │ Composer │ Markdown │ Stores (Zustand) │
│                      └──────────┬───────────────────────────┤
│                    @tauri-apps/api (invoke bridge)          │
├─────────────────────────────────────────────────────────────┤
│                     Tauri 2 Core (Rust)                       │
│  commands/ ──── core/(AppState) ──── database/(SQLx+SQLite)  │
│      │                                │                      │
│      └──────── invite_handler ────────┘                      │
│  (future: inference/, mcp/, agents/, providers/, server/)    │
├─────────────────────────────────────────────────────────────┤
│  SQLite (WAL, migrations/ embedded)  •  OS credential store  │
└─────────────────────────────────────────────────────────────┘
```

## Backend (src-tauri)

### Layers

| Module | Responsibility |
|--------|----------------|
| `main.rs` | Windows subsystem entry point |
| `lib.rs` | Tauri builder, tracing init, AppState setup, command registration |
| `commands/` | `#[tauri::command]` handlers per domain (app, conversations, messages, projects, settings) |
| `core/` | `AppState` (DB pool + session state), `AppError` / `AppResult` |
| `database/` | Migration runner, model structs, repository functions |

### State

`AppState` is managed by Tauri and injected into every command via `State<'_, AppState>`:

- **`db: SqlitePool`** — shared connection pool (max 8 connections, WAL mode)
- **`data_dir: PathBuf`** — resolved app-data location (`%APPDATA%\com.nexusai.desktop`)
- **`session: SessionState`** — runtime atomics (HTTP server, model loaded) and settings cache

### Errors

`AppError` implements `Serialize`, so command failures reach the frontend as:

```json
{ "code": "not_found", "message": "conversation abc..." }
```

## Database schema

| Table | Purpose |
|-------|---------|
| `conversations` | Chat sessions (title, agent mode, provider/model refs) |
| `messages` | Message rows with role, content, tool-call metadata |
| `projects` / `project_files` | Workspaces and attached reference files |
| `providers` | Local/cloud provider configs (API key stored as ref only) |
| `models` | Local GGUF + remote models with sampling params |
| `mcp_servers` | MCP server config (transport, command/args, perms) |
| `agents` | Agent mode configs and permissions |
| `tool_executions` | Audit log of tool calls |
| `user_settings` | Key/value app settings |
| `usage_statistics` | Token usage aggregated per provider/model/day |

Migrations are embedded into the binary via `sqlx::migrate!()` and run automatically at startup.

## Frontend (src)

| Piece | Responsibility |
|-------|----------------|
| `components/Sidebar.tsx` | Navigation + conversation list + search |
| `components/ChatView.tsx` | Message list, mock streaming (real engine in Phase 2) |
| `components/Composer.tsx` | Multiline input, agent-mode selector, send/stop |
| `components/MessageBubble.tsx` | User/assistant/error bubbles |
| `components/Markdown.tsx` | Markdown + syntax highlighting + copy button |
| `stores/` | Zustand stores (app UI, conversations) |
| `lib/api.ts` | Type-safe `invoke` bindings for every command |
| `types/` | Shared TS types mirroring Rust structs |

## Design decisions

- **Rust for all backend work** — no Node.js in production paths.
- **SQLx compile-time migrations** — schema always in sync with code.
- **camelCase bridge** — Tauri auto-converts JS args; payload structs keep multi-field commands tidy.
- **Low footprint** — LTO + `strip` in release; lazy-loading of heavier UI (Monaco, syntax highlighters) deferred to when screens need them.
- **Capability-based permissions** — default capability only opens the main window.