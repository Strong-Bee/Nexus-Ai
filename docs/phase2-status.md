# Phase 2 — Status Report

## Objective

Integrate llama.cpp, implement GGUF model management, manage the inference server lifecycle, and implement real streaming chat.

## Architecture

```
src-tauri/src/
├── inference/
│   ├── gguf.rs         # GGUF header + metadata parser (magic, KV, quantization)
│   ├── server.rs       # llama-server lifecycle: detect → spawn → health → stop
│   ├── client.rs       # OpenAI-compatible client + incremental SSE parser
│   └── manager.rs      # InferenceManager: stream → Tauri events + cancel
├── models/mod.rs       # Directory scan + inspection helpers
└── commands/
    ├── models.rs       # scan/inspect/import/list/delete/load/unload/status
    └── inference.rs    # server start/stop, chat_send, chat_stop
src/
├── features/models/ModelLibrary.tsx   # Scan, import, load/unload UI
├── lib/stream.ts                      # Tauri event streaming bridge
├── stores/modelStore.ts               # Model/server UI state
└── components/ChatView.tsx            # Real streaming w/ mock fallback
```

## Streaming flow

1. Frontend calls `chat_send` (command returns immediately).
2. Rust spawns a tokio task that streams SSE from the OpenAI-compatible endpoint.
3. Each token emits `inference://token { conversationId, text, tokens }`.
4. On finish/cancel, emits `inference://done { finished, cancelled, error, usage }`.
5. Frontend subscribes via `listen()` and renders incrementally.
6. `chat_stop` sets a cancel flag checked every frame.

## Acceptance criteria — results

| # | Criterion | Status |
|---|-----------|--------|
| 1 | `scan_model_directories` finds `.gguf` files | ✅ GGUF discovery test |
| 2 | `inspect_gguf_file` reads real metadata | ✅ Parser tests (architecture, ctx, quantization) |
| 3 | `llama_server` auto-detect + spawn + health | ✅ Detection order: setting → PATH → common dirs |
| 4 | Real streaming chat with stop support | ✅ SSE parser + event bridge + cancel flag |
| 5 | Model Library UI with load/unload | ✅ `ModelLibrary.tsx` |
| 6 | Graceful shutdown / orphan handling | ✅ `LlamaServer::stop` kills child (+ taskkill fallback) |

## Delivered tests

- **GGUF parser** — valid file parse, reject non-GGUF, quantization labels, recursive discovery.
- **SSE/client** — token delta, multiline data, `[DONE]`, usage chunks, malformed JSON, separator detection, request serialization.
- **Server** — default config, initial status.

Total suite: 27 tests (11 inference + 4 core + 8 database + 4 GGUF).

## Notes / deferred

- Full llama.cpp binary + GGUF model are external, per user's "auto-detect + manual guide" choice. The UI clearly instructs users where to get them; nothing is auto-downloaded.
- Non-streaming completion path (`complete_text`) is ready for provider tests in Phase 3.
- Hardware/monitoring gauges (RAM/VRAM) arrive in Phase 7.

## Branding

- `public/nexus-ai-logo.svg` — full wordmark logo (welcome screen).
- `public/nexus-ai-mark.svg` — icon-only mark (sidebar + favicon).
- `public/nexus-ai-icon.svg` — square icon source for `tauri icon` (app/taskbar icon).
- `public/Nexus AI Neon Orbit Logo.png` — raster logo (transparent RGBA).