# MCP Servers

Model Context Protocol server management. Configuration is persisted and
editable; the protocol client (connect / tools) is the next increment.

## Config model

Table `mcp_servers`: id, name, transport (`stdio` | `http` | `sse`), command,
args (JSON array), url, env (JSON object), working_dir, permission
(`ask`/`allow`/`deny`), enabled, auto_connect.

## Commands (`commands/mcp.rs`)

`create_mcp_server`, `list_mcp_servers`, `get_mcp_server`, `update_mcp_server`,
`toggle_mcp_server`, `delete_mcp_server`.

## UI

`features/mcp/McpPage.tsx` — server cards (transport badge, command/URL, enable
toggle) with an editor drawer: name, transport, command + args (JSON) +
working dir (STDIO) or URL (HTTP/SSE), environment (JSON), tool permission,
enabled and auto-connect. No servers are hardcoded — add any MCP server
(filesystem, git, fetch, …).

## Client (implemented)

- **STDIO** (`mcp/client.rs`): spawns the server process, JSON-RPC 2.0 over
  newline-delimited stdout/stdin, background reader dispatching responses by id,
  30s request timeout.
- **Streamable HTTP** (`mcp/http.rs`): JSON-RPC over HTTP POST, parses JSON or
  SSE (`text/event-stream`) responses.
- **Handshake**: `initialize` → `notifications/initialized`.
- **Discovery**: `tools/list`, `resources/list`, `prompts/list` (cached per
  connection).
- **Execution**: `tools/call` via `mcp_call_tool`, honoring server permission
  (`deny` rejects; `ask` requires `confirmed`; `allow` passes) and writing an
  audit row to `tool_executions`.
- **Lifecycle**: `mcp_connect`, `mcp_disconnect`, `mcp_connection_info`,
  `mcp_list_tools`; auto-connect on launch for enabled servers with
  `auto_connect = 1`.
- **Verified** by an end-to-end integration test against a mock Node MCP server
  (`tests/mcp.rs` + `tests/fixtures/mock_mcp.js`): initialize, tools/list,
  tools/call.

## Remaining

- Surface discovered MCP tools to the agent engine (Phase 5) so models can call
  them automatically.
- Per-tool approval UI (frontend confirm dialog before `confirmed: true`).