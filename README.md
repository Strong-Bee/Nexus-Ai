<div align="center">

<img src="public/nexus-ai-logo.svg" alt="NEXUS AI Desktop" width="180" />

# NEXUS AI Desktop

**A production-grade, local-first desktop AI assistant — run models on your machine, connect tools, and build your own agents.**

[![Rust](https://img.shields.io/badge/Rust-stable-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)](https://react.dev/)
[![TypeScript](https://img.shields.io/badge/TypeScript-5-3178C6?logo=typescript&logoColor=white)](https://www.typescriptlang.org/)
[![SQLite](https://img.shields.io/badge/SQLite-embedded-003B57?logo=sqlite&logoColor=white)](https://sqlite.org/)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D6?logo=windows&logoColor=white)](#)
[![Tests](https://img.shields.io/badge/tests-54%20passing-34d399)](#testing)
[![No Electron](https://img.shields.io/badge/UI-Tauri%20%2B%20WebView2-6c8cff)](#)
[![License](https://img.shields.io/badge/license-MIT-34d399)](LICENSE)
[![Website](https://img.shields.io/badge/website-live-34d399)](https://strongbee-nexus-ai.netlify.app)

**🌐 Website & docs:** <https://strongbee-nexus-ai.netlify.app>

</div>

---

## Why NEXUS AI Desktop

Most "AI desktop apps" are thin wrappers around a cloud API. NEXUS AI Desktop is a **complete, extensible local AI platform**:

- 🔒 **Private by default** — run GGUF models fully offline via a managed `llama-server`. Your prompts never leave the machine unless you choose a cloud provider.
- ⚡ **Native & lightweight** — a **Rust** backend with **Tauri 2** and **WebView2**. No Electron, no Docker, low idle memory.
- 🧩 **Extensible** — MCP tools, custom agents, projects, a sandboxed file assistant, and an optional OpenAI-compatible HTTP API.
- 🎛️ **Bring your own models** — download from **Local AI Zone** and **Hugging Face**, or point to any GGUF on disk. Choose your own storage folder.
- ☁️ **Cloud when you want it** — OpenAI, Anthropic, Gemini, OpenRouter, Ollama, LM Studio or any OpenAI-compatible endpoint, with API keys stored in the **OS credential store**.

> **8 development phases · 54 automated tests · installable Windows app (NSIS + MSI).**

---

## Table of contents

- [Features](#features)
- [Architecture](#architecture)
- [Tech stack](#tech-stack)
- [Getting started](#getting-started)
- [Configuration & data](#configuration--data)
- [Security](#security)
- [Testing](#testing)
- [Project structure](#project-structure)
- [Documentation](#documentation)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [Support](#support)
- [License](#license)

---

## Features

| Area | What you get |
|------|---------------|
| **Local LLM engine** | Managed `llama-server` lifecycle (auto-detect executable, start/stop, health polling), streaming tokens, sampling controls, GGUF metadata inspection. |
| **Model downloads** | Browse & download GGUF from **Local AI Zone** (40k+ catalog) and **Hugging Face** repos — streaming progress, cancel, sharded files, one-click import. |
| **Auto-start** | On launch, auto-detect a model (configured → default → models folder) and start the server. The llama.cpp runtime is **auto-downloaded on first run**. |
| **Multi-provider** | Local (llama.cpp, LM Studio, Ollama) and cloud (OpenAI, Anthropic, Gemini, OpenRouter, custom). Secure API-key storage in the OS keychain. |
| **MCP tools** | STDIO + Streamable HTTP client: initialize handshake, discover tools/resources/prompts, execute with per-server permissions and an audit log. |
| **Custom agents** | Build agents with roles, prompts, modes and 22 vector avatars. A bounded **multi-step tool-calling loop** executes MCP tools. |
| **Virtual Office** | A live 2D room where agents sit at desks and light up while working — plus a simulation mode. |
| **Projects & files** | Project workspaces with instructions and reference files; a **sandboxed** file editor with diff preview, apply and discard. |
| **Local API & monitoring** | Optional OpenAI-compatible HTTP server (Axum, bearer auth, streaming proxy) and a live CPU/RAM/server monitor. |
| **Settings** | 12 sections (appearance, providers, MCP, agents, hardware, storage, security, diagnostics…) persisted to SQLite, dark/light themes. |

---

## Architecture

```mermaid
flowchart TB
  UI["React + TypeScript<br/>(sidebar, chat, agents, office)"] -->|invoke / events| CORE["Tauri 2 Core (Rust)"]
  CORE --> CMDS["commands/*"]
  CMDS --> DB[("SQLite (SQLx, migrations)")]
  CMDS --> INF["inference<br/>llama.cpp lifecycle + SSE"]
  CMDS --> PROVIDERS["providers + OS keychain"]
  CMDS --> MCP["mcp client<br/>STDIO + Streamable HTTP"]
  CMDS --> AGENTS["agent engine<br/>tool-calling loop"]
  CMDS --> DL["download<br/>Local AI Zone + Hugging Face"]
  CMDS --> SRV["Axum local API"]
  CMDS --> MON["monitoring (sysinfo)"]
  AGENTS --> MCP
  AGENTS --> INF
  INF --> LS["llama-server (managed process)"]
```

**Long-running work** (inference, downloads, agent runs) streams to the UI through Tauri events; persistent state lives in SQLite, and secrets live in the OS credential store.

---

## Tech stack

| Layer | Technologies |
|-------|--------------|
| **Backend** | Rust, Tauri 2, Tokio, SQLx (SQLite), Axum, Reqwest, Serde, `tracing`, `keyring` (OS keychain), `sysinfo`, `zip` |
| **Frontend** | React 19, TypeScript, Vite, Tailwind CSS 4, Zustand, TanStack Query, react-markdown, react-syntax-highlighter, Monaco-ready |
| **AI runtime** | llama.cpp (`llama-server`), GGUF, OpenAI-compatible APIs, Model Context Protocol |
| **Data** | SQLite (WAL), embedded migrations, OS credential store for secrets |

---

## Getting started

### Prerequisites

- **Rust** (stable, MSVC toolchain) — only to build from source
- **Node.js 18+** — only to build from source
- **Tauri prerequisites** — Visual Studio Build Tools (C++) and WebView2 runtime
- *(optional)* a GGUF model; the app can download one for you

### Install (Windows)

Download the installer from the repository's **Releases**, or build it yourself:

```bash
npm install
npm run tauri build
# → src-tauri/target/release/bundle/nsis/*-setup.exe
# → src-tauri/target/release/bundle/msi/*.msi
```

### Run from source

```bash
git clone https://github.com/Strong-Bee/Nexus-Ai.git
cd Nexus-Ai
npm install
npm run tauri dev
```

### First run

1. **Models → Download models** and grab a small GGUF (or import a local file).
2. Click **Load** — or let the auto-start engine load it next launch.
3. Open **Chat**, pick a model/provider and start chatting.
4. *(Optional)* add an MCP server, then build an agent in **Agents**.

---

## Configuration & data

- **Database:** `%APPDATA%\com.nexusai.desktop\nexus-ai.db` (SQLite, WAL mode). Migrations run automatically at startup.
- **Models folder:** configurable in *Settings → Model settings* (any location).
- **llama.cpp runtime:** auto-downloaded to `%APPDATA%\com.nexusai.desktop\llama\` on first run, or point to your own `llama-server` in settings.
- **API keys:** stored in the **Windows Credential Manager** (never in the database).

---

## Security

- **Secrets in the OS keychain** — provider API keys are stored via `keyring`, keyed per provider.
- **Filesystem sandbox** — the file assistant only reads/writes inside configured project folders (canonicalized path checks).
- **Tool permissions** — each MCP server has `allow` / `ask` / `deny`; executions are audited in `tool_executions`.
- **Local-only by default** — the optional HTTP API binds to `127.0.0.1` and is disabled until enabled; bearer auth is optional.
- **Safe errors** — a single typed `AppError` is serialized to the UI; no panics in command paths.

---

## Testing

```bash
cargo test --manifest-path src-tauri/Cargo.toml   # 54 Rust tests
npm run typecheck                                  # TypeScript
npm run build                                      # production frontend
```

Coverage includes: database CRUD + cascades, migrations & seeds, GGUF parsing, SSE parsing, provider probe (mock HTTP server), MCP client end-to-end (mock MCP server), file sandbox, agent tool-call parsing, and HTTP server auth.

---

## Project structure

```
nexus-ai/
├── src-tauri/                    # Rust backend
│   ├── src/
│   │   ├── main.rs               # entry point
│   │   ├── lib.rs                # Tauri builder + command registration
│   │   ├── commands/             # command handlers (app, chat, models, providers, mcp, agents, files, system…)
│   │   ├── core/                 # AppState, AppError
│   │   ├── database/             # pool, migrations runner, repositories
│   │   ├── inference/            # GGUF parser, llama-server lifecycle, SSE client, runner
│   │   ├── providers/            # provider connectivity probe
│   │   ├── mcp/                  # STDIO + HTTP client, discovery, execution
│   │   ├── agents/               # execution engine
│   │   ├── download/             # Local AI Zone + Hugging Face + streaming downloader
│   │   ├── llama_bootstrap/      # auto-download llama.cpp runtime
│   │   ├── server/               # Axum local API proxy
│   │   ├── monitoring/           # sysinfo metrics
│   │   ├── security/             # OS keychain secrets
│   │   └── startup.rs            # auto-start engine
│   ├── migrations/               # SQL migrations (embedded)
│   └── tests/                    # integration tests (db, gguf, providers, mcp)
├── src/                          # React frontend
│   ├── components/               # sidebar, chat, composer, markdown, UI primitives
│   ├── features/                 # models, providers, mcp, agents, office, projects, files, settings, monitor
│   ├── stores/                   # Zustand stores
│   ├── lib/                      # typed invoke bridge, streaming, dialog
│   └── types/
├── docs/                         # architecture, phases, feature guides
├── public/                       # logos + 22 agent avatar SVGs
└── package.json
```

---

## Documentation

- [Architecture](docs/architecture.md)
- [Models & downloads](docs/models.md)
- [Providers](docs/providers.md) · [MCP](docs/mcp.md) · [Agent engine](docs/agent-engine.md)
- [Files](docs/files.md) · [Settings](docs/settings.md) · [Server & monitoring](docs/server-monitoring.md)
- [Build & install](docs/build.md)

---

## Roadmap

| Phase | Scope | Status |
|:-----:|-------|:------:|
| 1 | Scaffold, layout, SQLite, command architecture | ✅ |
| 2 | llama.cpp, GGUF management, streaming chat | ✅ |
| 3 | Providers (local + cloud), OS-keychain keys | ✅ |
| 4 | MCP client (STDIO + HTTP), tools & permissions | ✅ |
| 5 | Agent execution engine (tool-calling loop) | 🔶 core |
| 6 | Projects + file assistant (sandbox, diff) | ✅ |
| 7 | Local HTTP API + monitoring | ✅ |
| 8 | Tests, hardening, Windows installer (NSIS + MSI) | ✅ |

Next: native OpenAI tool-calling, resident multi-agent orchestration, per-tool approval UI, auto-update.

---

## Contributing

Contributions are welcome — bugs, features, docs and translations.

1. Fork the repository and create a focused branch.
2. Run `npm run tauri dev`; test with `cargo test` and `npm run typecheck`.
3. Open a pull request describing the change.

See the contributing guide on the website for details.

---

## Support

If NEXUS AI Desktop helps you, you can support its development:

- **QRIS** — scan the code in [`docs/SUPPORT.md`](docs/SUPPORT.md) (Indonesian banks / e-wallets).
- **Crypto** — BTC, ETH, USDT (TRC-20), SOL addresses in [`docs/SUPPORT.md`](docs/SUPPORT.md).
- Use the **Sponsor** button on GitHub (configured via `.github/FUNDING.yml`).

You can also support the project by starring the repo, reporting bugs, improving
docs, or contributing code.

---

## License

Released under the **MIT License** — see [LICENSE](LICENSE).

© 2026 NEXUS AI. Free to use, modify and distribute with attribution.