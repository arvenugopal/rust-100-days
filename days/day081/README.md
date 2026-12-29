# Day 081: MCP JSON-RPC Init

**Goal:** answer the MCP `initialize` handshake: agree on a protocol version, share capabilities, and wait for the client's `initialized` notice before doing real work.

## Theory
- The **Model Context Protocol (MCP)** lets AI apps (clients) use tools and data from separate programs (servers). Messages are **JSON-RPC 2.0**: each request has `jsonrpc: "2.0"`, an `id`, a `method` and `params`; the reply carries the same `id` with either `result` or `error`.
- A message with no `id` is a **notification**. It never gets a reply.
- With the stdio transport, the client starts the server as a child process and they exchange one JSON message per line on stdin and stdout. Logs must go to stderr, or they corrupt the stream.
- A session starts with a handshake:
  1. The client sends `initialize` with the `protocolVersion` it wants, its `capabilities` and `clientInfo`.
  2. The server replies with the version it will use (the same one if it supports it, otherwise its own latest), its `capabilities` (for example `tools`) and `serverInfo`.
  3. The client sends the `notifications/initialized` notification. Only then should the server handle normal requests; `ping` is allowed at any time.
- This lesson follows the 2025-11-25 revision of the spec. The protocol is still changing, so check the current revision at modelcontextprotocol.io before building a real server.
- The full working server is in `projects/day92_mcp_server`, built with `serde_json`. Days 81 to 85 build its parts with std only.

## Code in `main.rs`
- A small JSON helper (parse and print) sits at the top so the file needs no crates.
- `Server` moves through `Phase::New`, `Initializing` and `Ready`.
- `handle_line` reads one message and returns `Some(reply)` for requests or `None` for notifications.
- `initialize` picks the version, records the client's name and answers with capabilities and server info. Other requests before the handshake finishes get an error.

## Exercise
Reject a second `initialize` on the same session with an error saying it is already initialized, and add a test.

## Run it
```bash
cd days/day081
rustc --edition 2021 --test main.rs -o /tmp/day081_test && /tmp/day081_test
rustc --edition 2021 main.rs -o /tmp/day081 && /tmp/day081
```
