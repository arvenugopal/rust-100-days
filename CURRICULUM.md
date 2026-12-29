# 100 Days of Rust — Curriculum

## Phase 1: Foundations (Days 1–20)
- **Days 1–5:** `cargo new`, variables, mutability, shadowing, scalar/compound types, functions
- **Days 6–10:** Ownership, move semantics, borrowing (`&T`, `&mut T`), slices
- **Days 11–15:** Structs, methods (`impl`), enums, `Option<T>`, `match`
- **Days 16–20:** Modules, crates, `Result<T, E>`, `?` operator, mini CLI calculator

## Phase 2: Intermediate Rust (Days 21–40)
- **Days 21–25:** `Vec`, `String` vs `&str`, `HashMap`, `HashSet`
- **Days 26–30:** Generics, traits, trait bounds, `derive` macros
- **Days 31–35:** Lifetimes, closures, iterators (`map`, `filter`, `fold`)
- **Days 36–40:** Unit tests, integration tests, doc tests

## Phase 3: Async, JSON & Web (Days 41–80)
- **Days 41–50:** `serde` & `serde_json`, file I/O, environment config
- **Days 51–60:** `tokio` async/await, `mpsc` channels, timeouts
- **Days 61–70:** `axum` REST APIs, structured logging (`tracing`)
- **Days 71–80:** Benchmarking, hardening, packaging

## Phase 4: AI Engineering in Rust (Days 81–100)
- **Days 81–90 (AI Agents):** Tool registry, structured JSON outputs, step & budget guards → `projects/day85_ai_agent`
- **Days 91–95 (MCP Servers):** JSON-RPC 2.0 over stdio (`initialize`, `tools/list`, `tools/call`) → `projects/day92_mcp_server`
- **Days 96–100 (RAG):** Document chunking, bag-of-words/cosine similarity, grounded answers → `projects/day100_rag_assistant`
