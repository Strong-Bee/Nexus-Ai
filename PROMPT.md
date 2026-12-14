# PROJECT: NEXUS AI DESKTOP

## 1. ROLE & OBJECTIVE

Act as a Senior Rust Engineer, AI Infrastructure Architect, Desktop Application Engineer, and UI/UX Designer.

Build a production-ready desktop AI assistant application inspired by Claude Desktop, with advanced capabilities for local LLM inference, MCP integration, AI agents, tool execution, and multiple AI providers.

The application must prioritize:
- Lightweight resource consumption.
- High performance.
- Native Rust backend.
- Local-first architecture.
- Modular and extensible design.
- Secure tool execution.
- Modern desktop user experience.

The application name is **NEXUS AI Desktop**.

Do not build a simple chatbot prototype. Build a complete, extensible desktop AI platform.

---

## 2. TECHNOLOGY STACK

### Backend
- Rust (stable).
- Tauri 2.
- Tokio async runtime.
- Axum for optional local HTTP server.
- Serde / Serde JSON.
- SQLx with SQLite.
- Reqwest for HTTP requests.
- Tracing for logging.
- Rustls for TLS.

### Frontend
- React.
- TypeScript.
- Vite.
- Tailwind CSS.
- shadcn/ui.
- Lucide Icons.
- Zustand for state management.
- TanStack Query.
- React Markdown.
- Monaco Editor for code editing.

### AI Infrastructure
- llama.cpp integration.
- GGUF model support.
- llama-server process management.
- OpenAI-compatible API support.
- Anthropic-compatible API support where supported by providers.
- MCP protocol support.

Use Rust wherever practical. Avoid unnecessary Node.js processes in production.

---

## 3. LOCAL LLM ENGINE

Implement a complete local model management and inference subsystem.

### GGUF Support
Support:
- GGUF model loading.
- GGUF model discovery.
- Model metadata inspection.
- Model selection.
- Model unloading.
- Context size configuration.
- Temperature configuration.
- Top-P configuration.
- Top-K configuration.
- Repeat penalty.
- GPU offloading configuration.
- CPU thread configuration.
- Batch size configuration.
- Context window management.

### Inference Engine

Integrate llama.cpp through a managed llama-server process.

Features:
- Start and stop inference server.
- Automatically detect llama-server executable.
- Configure model path.
- Configure host and port.
- Monitor inference health.
- Stream generated tokens.
- Handle inference errors.
- Manage multiple model profiles.
- Monitor RAM and VRAM usage where supported.
- Automatically terminate orphaned processes.

Provide an OpenAI-compatible local endpoint:

http://127.0.0.1:8080/v1

Support configurable ports.

### Model Manager UI

Create a model management interface with:
- Model library.
- Import GGUF files.
- Model details.
- Model size.
- Quantization information.
- Context configuration.
- Hardware configuration.
- Running status.
- Load/unload controls.

Never automatically download huge models without explicit user approval.

---

## 4. MCP INTEGRATION

Implement a comprehensive Model Context Protocol client.

Support MCP transports:
- STDIO.
- Streamable HTTP.
- SSE compatibility where supported by the MCP SDK/protocol version.

### MCP Features

- Add MCP servers.
- Edit MCP server configuration.
- Remove MCP servers.
- Enable/disable MCP servers.
- Connect/disconnect MCP servers.
- Discover MCP tools.
- Discover MCP resources.
- Discover MCP prompts.
- Execute MCP tools.
- Handle tool results.
- Handle server notifications.
- Handle connection failures.
- Automatically reconnect when appropriate.
- Display server logs.

### MCP Configuration

Support configuration similar to Claude Desktop:

{
  "mcpServers": {
    "filesystem": {
      "command": "npx",
      "args": [
        "-y",
        "@modelcontextprotocol/server-filesystem",
        "C:\\Users\\User\\Documents"
      ]
    }
  }
}

The configuration must be editable through the UI.

Support environment variables and configurable working directories.

Do not hardcode MCP servers.

### MCP Security

- Require user approval for sensitive tool execution.
- Display tool name and arguments before approval.
- Restrict filesystem access to configured directories.
- Validate server configurations.
- Protect sensitive environment variables.
- Provide per-server permissions.
- Log tool execution history.

---

## 5. AI AGENT SYSTEM

Create a modular agent execution engine.

### Agent Capabilities

- Reasoning loop.
- Tool selection.
- Tool execution.
- Tool result processing.
- Multi-step task execution.
- Context management.
- Conversation memory.
- Task planning.
- Error recovery.
- Maximum iteration limits.
- Cancellation support.

### Agent Modes

1. Chat Mode
2. Code Assistant
3. Research Agent
4. MCP Agent
5. File Assistant
6. Autonomous Agent

Autonomous execution must be permission-controlled.

### Tool Calling

Support:
- Native model tool calling when available.
- OpenAI-compatible tool calling.
- JSON-based tool calling.
- MCP tool invocation.
- Local application tools.

If a GGUF model does not support native tool calling, provide an optional constrained JSON tool-calling fallback.

Never assume all GGUF models support identical tool-calling capabilities.

---

## 6. AI PROVIDERS

Build a provider abstraction layer.

Support:

### Local Providers
- llama.cpp.
- LM Studio.
- Ollama.

### Cloud Providers
- OpenAI-compatible APIs.
- Anthropic API.
- Google Gemini API.
- OpenRouter.
- Custom API endpoints.

Features:
- API key management.
- Base URL configuration.
- Model selection.
- Connection testing.
- Provider switching.
- Streaming responses.
- Timeout configuration.

Store credentials securely using the operating system's credential storage where possible.

---

## 7. CHAT INTERFACE

Create a polished interface inspired by Claude Desktop.

### Sidebar
- New conversation.
- Conversation history.
- Search conversations.
- Projects.
- MCP servers.
- Models.
- Agents.
- Settings.

### Main Chat
- Message rendering.
- Markdown support.
- Syntax highlighting.
- Code blocks.
- Copy code.
- Regenerate response.
- Edit previous message.
- Stop generation.
- Streaming responses.
- File attachments.
- Drag and drop.
- Image attachments.
- Tool execution indicators.

### Composer
- Multiline input.
- Model selector.
- Provider selector.
- Agent mode selector.
- Attachment button.
- MCP tools indicator.
- Send/stop button.

### Design

Use a modern, minimal, professional dark interface.

Design references:
- Claude Desktop.
- Cursor.
- ChatGPT Desktop.
- Linear.

Avoid excessive animations and unnecessary visual effects.

Support light and dark themes.

---

## 8. PROJECT WORKSPACES

Implement project-based conversations.

Features:
- Create projects.
- Project instructions.
- Project-specific conversations.
- Attach reference files.
- Configure project MCP access.
- Project-specific model settings.
- Persistent project context.

---

## 9. FILE AND CODE ASSISTANT

Implement local file integration.

Capabilities:
- Read files.
- Analyze source code.
- Search project files.
- Explain code.
- Generate code.
- Edit files with approval.
- Create files with approval.
- Diff preview.
- Apply/revert changes.
- Project directory selection.

Support common formats:
- Rust.
- JavaScript.
- TypeScript.
- Python.
- PHP.
- HTML.
- CSS.
- JSON.
- YAML.
- Markdown.
- SQL.

All filesystem operations must respect configured permissions.

---

## 10. LOCAL HTTP SERVER

Provide an optional local API server.

Default:
http://127.0.0.1:8080

Endpoints:

GET /health

GET /v1/models

POST /v1/chat/completions

POST /v1/completions

Support:
- OpenAI-compatible request formats.
- Streaming SSE responses.
- Authentication with optional API keys.
- CORS configuration.
- Server start/stop controls.

The HTTP server must be disabled by default until explicitly enabled.

Never expose the local server to public network interfaces without explicit user configuration.

---

## 11. DATABASE AND PERSISTENCE

Use SQLite.

Create database tables for:

- conversations
- messages
- projects
- project_files
- providers
- models
- mcp_servers
- agents
- tool_executions
- user_settings
- usage_statistics

Requirements:
- Database migrations.
- Foreign keys.
- Transaction support.
- Automatic persistence.
- Conversation search.
- Data export/import.
- Backup and restore.

Store secrets separately from ordinary database records.

---

## 12. SYSTEM MONITORING

Create a system monitoring panel.

Display:
- CPU usage.
- RAM usage.
- GPU information where available.
- VRAM usage where available.
- Model status.
- Inference server status.
- Token generation speed.
- Prompt processing speed.
- Context utilization.
- Active MCP connections.

Monitoring must not significantly affect application performance.

---

## 13. HARDWARE OPTIMIZATION

The application must run efficiently on low-resource computers.

Optimization targets:

- Low idle RAM usage.
- Minimal background processes.
- Lazy loading of application modules.
- Efficient async execution.
- Avoid unnecessary polling.
- Avoid memory leaks.
- Release resources when models are unloaded.

Provide hardware profiles:

1. Low-End
2. Balanced
3. Performance

CPU/GPU configuration must be adjustable.

Do not assume CUDA is available.

Support CPU inference and compatible GPU backends when available.

---

## 14. SECURITY ARCHITECTURE

Implement:
- Secure credential storage.
- MCP permission management.
- Tool approval workflow.
- Filesystem sandboxing.
- Command execution restrictions.
- Process lifecycle management.
- Input validation.
- Localhost-only API defaults.
- Audit logs.
- Safe error handling.

Never execute arbitrary commands or modify user files without appropriate authorization.

---

## 15. APPLICATION SETTINGS

Include:
- General settings.
- Appearance.
- Language.
- Model settings.
- Provider settings.
- MCP settings.
- Agent settings.
- API server settings.
- Hardware settings.
- Storage settings.
- Security settings.
- Logs and diagnostics.

---

## 16. PROJECT ARCHITECTURE

Use a modular Rust workspace.

Suggested structure:

nexus-ai/
├── src-tauri/
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── commands/
│   │   ├── core/
│   │   ├── inference/
│   │   ├── models/
│   │   ├── providers/
│   │   ├── mcp/
│   │   ├── agents/
│   │   ├── tools/
│   │   ├── database/
│   │   ├── security/
│   │   ├── monitoring/
│   │   └── server/
│   └── Cargo.toml
├── src/
│   ├── components/
│   ├── features/
│   │   ├── chat/
│   │   ├── models/
│   │   ├── providers/
│   │   ├── mcp/
│   │   ├── agents/
│   │   ├── projects/
│   │   └── settings/
│   ├── hooks/
│   ├── stores/
│   ├── lib/
│   ├── types/
│   └── App.tsx
├── public/
├── migrations/
├── scripts/
├── docs/
├── tests/
├── package.json
└── README.md

Adapt the architecture when necessary, but preserve clear separation of concerns.

---

## 17. DEVELOPMENT METHODOLOGY

Build the application incrementally.

PHASE 1:
- Initialize Tauri 2.
- Configure React and TypeScript.
- Build application layout.
- Create SQLite integration.
- Establish Rust command architecture.

PHASE 2:
- Integrate llama.cpp.
- Implement GGUF model management.
- Implement inference server lifecycle.
- Implement streaming chat.

PHASE 3:
- Implement AI provider abstraction.
- Add cloud provider support.
- Implement provider configuration.

PHASE 4:
- Implement MCP client.
- Add STDIO and Streamable HTTP.
- Implement MCP discovery and tool execution.
- Build MCP management UI.

PHASE 5:
- Implement agent execution engine.
- Add tool calling.
- Add permission system.
- Add multi-step task execution.

PHASE 6:
- Implement projects and file assistant.
- Add code editing and diff preview.
- Add persistent memory.

PHASE 7:
- Implement local HTTP API.
- Add monitoring.
- Optimize resource usage.

PHASE 8:
- Add tests.
- Fix bugs.
- Improve security.
- Build Windows installer.
- Create production release.

---

## 18. TESTING REQUIREMENTS

Write:
- Rust unit tests.
- Integration tests.
- MCP protocol tests.
- Database tests.
- Provider tests.
- Frontend component tests.
- End-to-end tests.

Verify:
- GGUF model loading.
- Inference streaming.
- MCP server connections.
- MCP tool execution.
- Provider switching.
- Conversation persistence.
- Application restart.
- Model unloading.
- API server lifecycle.

Do not mark a feature complete until it has been tested.

---

## 19. WINDOWS BUILD AND DISTRIBUTION

Primary target: Windows 10 and Windows 11.

Generate:
- Windows NSIS installer.
- Portable executable where feasible.
- Application icon.
- Version information.
- Installation documentation.
- Uninstallation support.

The application must not require Docker.

llama.cpp should be an optional managed dependency or configurable external executable.

---

## 20. FINAL DEVELOPMENT RULES

1. Build actual working functionality, not mock interfaces.
2. Use Rust for backend and system-level operations.
3. Keep frontend and backend cleanly separated.
4. Avoid unnecessary dependencies.
5. Avoid Electron.
6. Avoid Docker.
7. Do not hardcode model paths.
8. Do not hardcode MCP servers.
9. Do not expose API keys.
10. Handle all errors gracefully.
11. Make the application modular.
12. Keep resource usage low.
13. Maintain documentation.
14. Use proper Git commits.
15. Never silently overwrite user data.

Start by inspecting the development environment and creating the project architecture.

Before implementing each phase, explain the architecture and acceptance criteria briefly.

Then implement, run tests, fix errors, and proceed to the next phase.

The final result must be a functional, installable Windows desktop AI application, not merely a UI prototype.