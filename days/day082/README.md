# Day 082: MCP tools/list

**Goal:** answer `tools/list` so a client can discover what the server offers, with input schemas, paging and a change notice.

## Theory
- After the handshake, a client calls `tools/list` to learn which tools exist. The reply is `{"tools": [...]}`, each with a `name`, a `description` for the model and an `inputSchema` (JSON Schema, as on Day 73).
- The client usually shows these to the model, which then picks one. Clear names and descriptions directly affect how well the model uses your server.
- Long lists are **paged**: the reply may include `nextCursor`; the client sends it back as `params.cursor` to get the next page. The cursor is opaque: the client must not read meaning into it. An invalid cursor is an error (-32602).
- If the server said `"tools": {"listChanged": true}` during the handshake, it sends a `notifications/tools/list_changed` notification whenever tools are added or removed, and the client lists them again.
- Keep the order stable between calls, or paging can skip or repeat tools.

## Code in `main.rs`
- `ToolDef` holds a tool's name, description and input schema, and turns itself into JSON.
- `Server::list` returns one page of tools and a `nextCursor` when more remain. The cursor is the index of the next tool, written as text.
- `handle_line` routes `tools/list` and returns errors for a bad cursor.
- `add_tool` adds a tool and queues a `list_changed` notification in `outbox`.

## Exercise
Add `remove_tool(name)` that removes a tool, queues the same notification, and returns whether anything was removed. Test that the next `tools/list` no longer shows it.

## Run it
```bash
cd days/day082
rustc --edition 2021 --test main.rs -o /tmp/day082_test && /tmp/day082_test
rustc --edition 2021 main.rs -o /tmp/day082 && /tmp/day082
```
