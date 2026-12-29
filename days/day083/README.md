# Day 083: MCP tools/call

**Goal:** answer `tools/call`: run the named tool with its arguments and send back text content, telling protocol errors apart from tool errors.

## Theory
- A client runs a tool with `tools/call` and `params: {"name": "...", "arguments": {...}}`.
- The result holds a `content` list. Each item has a `type`; plain text is `{"type": "text", "text": "..."}`. Images and other types exist too.
- The spec separates two kinds of failure:
  - **Protocol errors** are JSON-RPC errors: the request itself is wrong, for example an unknown tool or missing `name` (code -32602, invalid params).
  - **Tool execution errors** are normal results with `"isError": true` and a message in `content`: the tool ran but couldn't do the job (bad input value, a failed lookup). The model sees these and can try again differently.
- A tool can also return `structuredContent`, a JSON object matching an `outputSchema` it declared, so programs can read the answer without parsing text. Keep the text version too for clients that only show text.
- Treat every argument as untrusted input: check its type before using it.

## Code in `main.rs`
- The tool definitions come from Day 82.
- `call` checks the request shape (protocol errors) and `run_tool` runs the tool (tool errors become `isError: true`).
- `add` also returns `structuredContent` with the sum.
- `main` sends a mix of good and bad calls and prints each reply.

## Exercise
Add a `repeat` tool with `text` and `times` (1 to 5). Return a tool error (not a protocol error) when `times` is outside that range, and test both cases.

## Run it
```bash
cd days/day083
rustc --edition 2021 --test main.rs -o /tmp/day083_test && /tmp/day083_test
rustc --edition 2021 main.rs -o /tmp/day083 && /tmp/day083
```
