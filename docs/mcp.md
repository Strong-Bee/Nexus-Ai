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

## Remaining (protocol client)

- STDIO: spawn process, JSON-RPC `initialize` → `tools/list` / `resources/list`
  / `prompts/list` → `tools/call`, notification handling, reconnect.
- Streamable HTTP transport.
- Tool execution approval + audit log (wire to `tool_executions`).
- Surface discovered tools to the agent engine (Phase 5).