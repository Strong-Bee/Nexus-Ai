## NEXUS AI Desktop — v0.1.0

The first public release of **NEXUS AI Desktop**, a production-ready, local-first desktop AI assistant built with **Rust, Tauri 2 and React**.

Run GGUF models on your machine, connect MCP tools, build custom agents and watch them work — with cloud providers when you want them.

---

### ✨ Highlights

- **Local LLM engine** — managed `llama-server` lifecycle (auto-detect, start/stop, health checks), streaming tokens, sampling controls and GGUF metadata inspection.
- **Automatic runtime** — the llama.cpp runtime is downloaded automatically on first run; models can be downloaded from **Local AI Zone** and **Hugging Face** (progress, cancel, sharded files, one-click import).
- **Multi-provider** — llama.cpp, LM Studio, Ollama, OpenAI, Anthropic, Gemini, OpenRouter and any OpenAI-compatible endpoint. API keys are stored in the **OS credential store**.
- **MCP tools** — STDIO + Streamable HTTP client with `initialize` handshake, tool/resource/prompt discovery, permissioned execution and an audit log.
- **Custom agents** — define roles and personas, pick from 22 vector avatars, and run a bounded multi-step tool-calling loop.
- **Virtual Office** — a live room where agents sit at desks and light up while working.
- **Projects & file assistant** — project workspaces with instructions and reference files; a sandboxed file editor with diff preview, apply and discard.
- **Local HTTP API & monitoring** — an optional OpenAI-compatible server (Axum, bearer auth, streaming proxy, localhost-only) plus a live CPU/RAM/server monitor.
- **Settings** — 12 sections persisted to SQLite, with dark/light themes.

### 🧱 Tech stack

Rust · Tauri 2 · Tokio · SQLx/SQLite · Axum · React 19 · TypeScript · Vite · Tailwind CSS 4 · Zustand · llama.cpp · MCP

### 🔒 Security

- API keys in the OS credential store (Windows Credential Manager).
- Filesystem sandbox for file operations (canonicalized path checks).
- Per-server tool permissions (`allow` / `ask` / `deny`) with audit logging.
- Local API bound to `127.0.0.1`, disabled until enabled.

### 🚀 Install (Windows 10/11)

**From source:**

```bash
git clone https://github.com/Strong-Bee/Nexus-Ai.git
cd Nexus-Ai
npm install
npm run tauri build
# installers:
#   src-tauri/target/release/bundle/nsis/*-setup.exe
#   src-tauri/target/release/bundle/msi/*.msi
```

Then run the app, download a model (Models → Download) and start chatting. llama.cpp is fetched automatically on first launch.

### ✅ Quality

- 54 automated Rust tests (database, migrations, GGUF, SSE, provider probe, MCP client, file sandbox, agent engine, HTTP auth).
- TypeScript type-check and production build green.

### 📚 Documentation

See `docs/` — architecture, models, providers, MCP, agents, files, settings, server & monitoring, and build guides.

### ⚠️ Notes

- Backend/protocol surfaced in this release; resident multi-agent orchestration, native OpenAI tool-calling and per-tool approval UI are planned next.
- No Docker and no Electron required.

**Full changelog:** initial release (8 development phases).

---

Thanks for trying NEXUS AI Desktop — contributions and feedback are welcome.