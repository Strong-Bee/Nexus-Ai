## NEXUS AI Desktop — v0.2.0

Chat management + model switching.

### ✨ New

- **Edit messages** — hover any user/assistant message and press **Edit**; edit inline,
  save with Enter (or the Save button), cancel with Esc.
- **Delete messages** — per-message **Delete** with a confirmation dialog.
- **Rename chats** — pencil button on any conversation in the sidebar.
- **Model menu in chat** — a select in the composer (visible even on an empty chat)
  lists your local GGUF models. The choice is remembered across restarts and the
  managed llama-server switches to it automatically before the next message.
- **“Auto” starts the server** — if models exist and no server is running, sending a
  message starts the remembered/first model instead of falling back to the demo reply.

### 🐞 Fixes

- **Edit/delete failed with “message not found”** — UI and DB used different message
  ids; the client id is now reused for user messages, and assistant replies carry the
  persisted id from the backend.
- **“another generation is already running” stuck** — a failed connection (server
  down/loading) left the active flag set; it is now always released and the error is
  reported, so the next message works.
- **False “loaded” state** — starting a model while another `llama-server` owned the
  port is now refused with a clear message instead of silently failing.
- **503 “Loading model” on first message** — startup now waits until `/v1/models`
  lists a model; a 503 is shown as “The model is still loading…”.
- **Last loaded model remembered** for auto-start, including loads from the chat menu.

### ✅ Quality

- 55 Rust tests (incl. message edit/delete), TypeScript + production build green.
- Live-tested: model switch from the chat menu, edit/delete on new and old messages,
  rename, server restart while chatting, 503 handling.

---

## NEXUS AI Desktop — v0.1.2

Maintenance release from a full live walkthrough of every screen and integration
(local inference, downloads, providers, MCP, projects, files, agents, settings).

### 🐞 Fixes

- **No console windows** — `llama-server`, MCP servers and helper processes are
  spawned hidden on Windows (the release build previously opened a console).
- **Model switching** — loading a different model now restarts `llama-server`
  instead of silently doing nothing, waits for `/health`, and reports startup
  failures (early exit / timeout) instead of claiming success.
- **Chat** — the assistant reply stays visible after streaming completes or is
  cancelled; the stream wrapper always settles (no stuck "Generating…", no lost
  replies on fast models); backend errors render as readable text.
- **Model downloads** — the Local AI Zone catalog tolerates `null` fields (the
  list now loads); Hugging Face listing accepts pasted URLs and explains
  not-found/private repos instead of a raw 401; empty-state hints.
- **Files** — displayed paths no longer include the Windows `\\?\` prefix.
- **Navigation** — the sidebar highlight stays in sync when a page switches the
  view (e.g. Agents → *Use in chat*).
- **Providers** — singular/plural model count in connection tests.

### ✅ Quality

- 54 Rust tests, TypeScript check and production build all green.
- Verified end-to-end in the running app: local chat + streaming + cancel,
  model download (19 MB GGUF) and import, model switching both directions,
  MCP disconnect/reconnect, provider test, project CRUD, file read/edit/apply,
  theme persistence, Virtual Office demo.

---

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