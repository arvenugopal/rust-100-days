# Capstone 2: MCP Server over stdio

A Model Context Protocol server that reads one JSON-RPC 2.0 message per line on stdin and writes replies to stdout.

## What it handles
| Method | Behaviour |
|---|---|
| `initialize` | Agrees a protocol version (the client's, if supported, else `2025-11-25`) and returns capabilities and `serverInfo` |
| `notifications/initialized` | Notification, so no reply |
| `ping` | Empty result |
| `tools/list` | `echo` and `word_count`, each with a JSON Schema for its input |
| `tools/call` | Runs the tool on its `arguments` and returns text content |

Every reply carries the request's own `id`. Errors use the JSON-RPC codes: `-32700` parse error, `-32600` invalid request, `-32601` unknown method, `-32602` bad params or unknown tool. Messages are parsed with `serde_json`, so field order and spacing don't matter.

## Run
```bash
cargo test -p day92_mcp_server
printf '%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}' \
  '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"echo","arguments":{"text":"hello"}}}' \
  | cargo run -q -p day92_mcp_server
```

## Protocol version note
This server follows the `initialize` handshake used up to MCP revision `2025-11-25`. Revision `2026-07-28` drops the handshake: every request carries its version in `_meta`, and servers implement `server/discover`. Supporting both is the natural next step for this capstone.
