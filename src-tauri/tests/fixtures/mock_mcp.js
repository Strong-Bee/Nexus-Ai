// Minimal mock MCP server over STDIO (newline-delimited JSON-RPC).
// Used by the Rust integration test to verify the MCP client handshake,
// tool discovery and tool execution.
process.stdin.setEncoding("utf8");
let buffer = "";
process.stdin.on("data", (chunk) => {
  buffer += chunk;
  let idx;
  while ((idx = buffer.indexOf("\n")) >= 0) {
    const line = buffer.slice(0, idx);
    buffer = buffer.slice(idx + 1);
    handle(line);
  }
});

function send(obj) {
  process.stdout.write(JSON.stringify(obj) + "\n");
}

function handle(line) {
  if (!line.trim()) return;
  let msg;
  try {
    msg = JSON.parse(line);
  } catch {
    return;
  }
  if (msg.id === undefined) return; // notification, ignore

  switch (msg.method) {
    case "initialize":
      send({
        jsonrpc: "2.0",
        id: msg.id,
        result: {
          protocolVersion: "2024-11-05",
          serverInfo: { name: "mock", version: "1.0.0" },
          capabilities: { tools: {} },
        },
      });
      break;
    case "tools/list":
      send({
        jsonrpc: "2.0",
        id: msg.id,
        result: {
          tools: [
            { name: "echo", description: "Echo text back", inputSchema: { type: "object" } },
            { name: "add", description: "Add two numbers", inputSchema: { type: "object" } },
          ],
        },
      });
      break;
    case "resources/list":
      send({ jsonrpc: "2.0", id: msg.id, result: { resources: [] } });
      break;
    case "prompts/list":
      send({ jsonrpc: "2.0", id: msg.id, result: { prompts: [] } });
      break;
    case "tools/call": {
      const args = (msg.params && msg.params.arguments) || {};
      let text;
      if (msg.params.name === "add") {
        text = String(Number(args.a || 0) + Number(args.b || 0));
      } else {
        text = String(args.text || "");
      }
      send({ jsonrpc: "2.0", id: msg.id, result: { content: [{ type: "text", text }] } });
      break;
    }
    default:
      send({ jsonrpc: "2.0", id: msg.id, error: { code: -32601, message: "method not found" } });
  }
}