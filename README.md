<div align="center">
  <img src="public/nexus-ai-logo.svg" alt="NEXUS AI Desktop" width="160" />
</div>

# NEXUS AI Desktop

A production-ready, local-first desktop AI assistant platform — inspired by Claude Desktop. Built with **Rust (Tauri 2)** on the backend and **React + TypeScript** on the frontend.

## Features

- **Local LLM engine** — GGUF import/management, llama.cpp integration, streaming inference (Phase 2)
- **Model downloads** — browse & download GGUF models from **Local AI Zone** and **Hugging Face**, with progress, cancel, sharded files, and one-click import
- **Auto-start engine** — on launch, auto-detect a model (setting / default / models folder) and start the local server automatically when enabled
- **MCP integration** — STDIO and Streamable HTTP transports, tool discovery and execution (Phase 4)
- **Multi-provider support** — llama.cpp, LM Studio, Ollama, OpenAI-compatible, Anthropic, Gemini, OpenRouter
- **Agent system** — 6 agent modes; **custom agent builder** for user-defined roles/personas (like custom bots), selectable in chat (full execution engine in Phase 5)
- **Virtual Office** — a live room where agent bots sit at desks and light up while working, with a demo "simulate activity" mode
- **Projects** — project-based conversations, instructions, reference files (Phase 6)
- **SQLite persistence** — conversations, messages, providers, models, MCP servers, agents, usage stats
- **Local HTTP server** — OpenAI-compatible API endpoint (disabled by default)

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Backend | Rust, Tauri 2, Tokio, SQLx (SQLite), Serde |
| Frontend | React 19, TypeScript, Vite, Tailwind CSS 4, Zustand, TanStack Query, React Markdown, Monospace |
| AI | llama.cpp (llama-server), GGUF, OpenAI-compatible API |

## Project Structure

```
nexus-ai/
├── src-tauri/                 # Rust backend
│   ├── src/
│   │   ├── main.rs            # Entry point
│   │   ├── lib.rs             # Tauri app builder + command registration
│   │   ├── commands/          # #![tauri] command handlers
│   │   ├── core/              # AppState, error types
│   │   └── database/          # SQLx pool, migrations, repositories
│   ├── migrations/            # SQL migrations (embedded at compile time)
│   └── tests/                 # Rust integration tests
├── src/                       # React frontend
│   ├── components/            # UI components (Sidebar, ChatView, Composer, ...)
│   ├── stores/                # Zustand stores
│   ├── lib/                   # Tauri API bridge, utils
│   └── types/                 # Shared TypeScript types
├── migrations/
├── docs/
└── package.json
```

## Development

### Prerequisites

- [Rust](https://rustup.rs/) (stable, MSVC toolchain)
- [Node.js](https://nodejs.org/) 18+
- [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) — Visual Studio Build Tools (C++), WebView2 runtime

### Run

```bash
npm install
npm run tauri dev
```

### Build (Windows installer)

```bash
npm run tauri build
```

### Tests

```bash
cargo test --manifest-path src-tauri/Cargo.toml   # Rust unit/integration tests
npm run typecheck                                  # TypeScript checks
```

## Database

SQLite database stored at `%APPDATA%\<identifier>\nexus-ai.db` (WAL mode). Migrations live in `src-tauri/migrations/` and run automatically on application startup. Secrets are stored separately from ordinary records (OS credential storage — planned).

## Roadmap

See `PROMPT.md` §17 for the phased development plan:

1. ✅ **Phase 1** — Tauri scaffold, React/TS, layout, SQLite, command architecture
2. ✅ **Phase 2** — llama.cpp integration, GGUF management, streaming chat
3. ✅ **Phase 3** — Provider abstraction (local + cloud), OS-keychain API keys, provider-aware chat
4. ✅ **Phase 4** — MCP client (STDIO + Streamable HTTP, discovery, tool execution, permissions, audit)
5. 🔶 **Phase 5** — Agent execution engine (tool-calling loop done); resident multi-agent orchestration next
6. ✅ **Phase 6** — Projects workspace + file assistant (sandboxed read/edit + diff)
7. ✅ **Phase 7** — Local HTTP API (Axum) + monitoring panel
8. ✅ **Phase 8** — Tests, hardening, Windows installer (NSIS + MSI) built

## License

Proprietary. © 2026 NEXUS AI.