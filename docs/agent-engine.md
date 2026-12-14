# Agent Execution Engine (Phase 5)

A bounded multi-step loop that lets the model call tools and continue until it
produces a final answer.

## Design

- Module: `src-tauri/src/agents/engine.rs` (`run`).
- **Tool calling**: constrained JSON protocol (works with any chat model,
  including GGUF without native tool support). The system prompt lists available
  tools and instructs the model to reply with a single-line JSON object:
  `{"tool":"<name>","arguments":{...}}` to call a tool, or normal text to finish.
- **Available tools** come from connected MCP servers, filtered by permission:
  - `allow` → included always
  - `ask` → included only when `auto_approve = true`
  - `deny` → excluded
- **Loop**: up to `max_iterations` (from the agent or settings). Each tool call
  is executed via the MCP manager, its result appended as a user message, and the
  model is called again. A non-JSON reply ends the loop.
- **Audit**: every tool call writes a `tool_executions` row (status, args,
  result, duration).
- **Events**: `agent://step` (per tool call), `agent://done` (final content),
  `agent://error`.

## Command

`run_agent(payload)` — resolves provider/local config, agent persona and
iteration limit, loads history from the DB, and runs the engine in a background
task. Persists the final assistant message.

## Frontend

When a custom agent with mode **autonomous** or **mcp** is selected in the
composer, `ChatView` routes the message to `run_agent` instead of plain chat,
renders tool steps (`🔧 tool(args)`) while streaming, and appends the final
answer from `agent://done`.

## Verified

- Unit tests for the JSON tool-call parser (`plain`, fenced, final text,
  JSON without `tool`, default arguments).
- End-to-end MCP tool execution is covered by `tests/mcp.rs`.

## Notes / future

- Native OpenAI tool-calling (function schema + `tool_calls`) can be added as an
  optimization; the JSON fallback remains for GGUF models.
- Mid-loop interactive approval UI (for `ask` servers with `auto_approve=false`).
- Local (non-MCP) app tools (file read, etc.) plug into the same loop.