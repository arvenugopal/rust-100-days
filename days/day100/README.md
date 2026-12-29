# Day 100: Day 100 Review & Capstone Prep

**Goal:** put the pieces together in one small help-desk assistant, review what each part of the course covered, and get ready for the four capstone projects.

## Theory
What the 100 days covered, and where it shows up in today's code:

| Days | Topic | Used today |
|------|-------|------------|
| 1–20 | Syntax, types, ownership, structs, enums, `match` | everywhere |
| 21–40 | `Option`/`Result`, modules, collections, traits, generics, iterators | `Result` errors, `BTreeMap`, iterator chains |
| 41–60 | Testing, smart pointers, threads, files, CLI, JSON, patterns | tests, newtype `RequestId` |
| 61–70 | Async, logging, HTTP, routing, middleware, rate limits, retries | structured log lines |
| 71–80 | Templates, tokens, tools, agent loop, guards, injection defence, redaction, audit | a tool call, redaction, audit chain |
| 81–85 | MCP: handshake, tools/list, tools/call, schemas, error codes | see the MCP capstone |
| 86–92 | RAG: chunking, terms, TF-IDF, scoring, top-k, grounding, citations | retrieval with a minimum score and a citation |
| 93–99 | Planner, executor, reviewer, approval, rollback, evals, metrics | approval for risky tools, counters, a tiny eval |

The four capstones in `projects/` are full Cargo projects that build on these days:

- `day85_ai_agent`: the tool-calling agent loop with a calculator tool and a step budget (Days 71–80).
- `day92_mcp_server`: an MCP server over stdio with `serde_json` (Days 81–85).
- `day96_multi_agent_orchestrator`: planner, executor and reviewer agents working together (Days 93–97).
- `day100_rag_assistant`: chunking, TF-IDF retrieval and grounded prompts with citations (Days 86–92).

Run them with `cargo test -p <name>` and `cargo run -p <name>` from the repository root.

Where to go next in the wider Rust world: `serde` and `serde_json` for data, `tokio` for async, `axum` for web services, `reqwest` for HTTP calls, `tracing` for logs, `clap` for command-line tools, and `thiserror`/`anyhow` for errors.

## Code in `main.rs`
- `Assistant::ask` runs one question through the whole path: redact it, log it, decide between a tool, an approval request and retrieval, answer, and write an audit entry.
- Retrieval uses word overlap (with a few synonyms such as "much" for "cost") and a minimum score, and cites the help page it used; a question with no good match gets "I don't know".
- `add` and `refund` are tools; `refund` needs approval, so the assistant asks instead of acting.
- The audit log is a hash chain (Day 80) and `verify_audit` checks it; counters track answers by kind.
- `eval` runs a handful of fixed questions and reports the pass count (Day 98).

## Exercise
Add a seventh help page (for example about paying in instalments) and an eval case for it, adding a synonym if the question and page use different words. Check that the eval still passes in full. Then pick one capstone, read its README, and run its tests.

## Run it
```bash
cd days/day100
rustc --edition 2021 --test main.rs -o /tmp/day100_test && /tmp/day100_test
rustc --edition 2021 main.rs -o /tmp/day100 && /tmp/day100
```
