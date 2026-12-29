# Day 085: MCP Error Codes

**Goal:** return the right JSON-RPC error for every kind of bad message, and keep the server alive when a tool fails badly.

## Theory
- JSON-RPC 2.0 defines five standard error codes:
  - **-32700 Parse error**: the line isn't valid JSON. The reply's `id` is `null`, because the id couldn't be read.
  - **-32600 Invalid request**: valid JSON but not a proper request: not an object, missing `method`, `jsonrpc` not `"2.0"`, or an `id` that isn't a string or number.
  - **-32601 Method not found**.
  - **-32602 Invalid params**: `params` has the wrong shape, or names an unknown tool.
  - **-32603 Internal error**: the server failed while handling a valid request.
- An error reply has `error: {code, message}` and may add `data` with details. Messages should help the caller; don't leak internals such as file paths or stack traces.
- Notifications (no `id`) never get a reply, not even an error, and an unknown notification is simply ignored.
- One bad request must never take the server down. `std::panic::catch_unwind` turns a panic inside a handler into a -32603 reply, and the server reads the next line.
- MCP also uses tool results with `isError: true` for failures inside a tool (Day 83). The codes here are for problems with the request itself.

## Code in `main.rs`
- `handle_line` checks a message step by step and returns the matching code at each step.
- `Server` keeps counters per error code, useful for metrics (Day 99).
- The `explode` tool panics on purpose; `catch_unwind` turns that into -32603 and the next request works normally.

## Exercise
Add a `data` field to -32602 errors listing the valid tool names, for example `"data": {"available": ["echo", "word_count"]}`, and test it.

## Run it
```bash
cd days/day085
rustc --edition 2021 --test main.rs -o /tmp/day085_test && /tmp/day085_test
rustc --edition 2021 main.rs -o /tmp/day085 && /tmp/day085
```
