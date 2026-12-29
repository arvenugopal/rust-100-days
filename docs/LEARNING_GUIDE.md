# Beginner's Learning Guide — 100 Days of Rust

## 1. Course Structure
- **Days 1–20:** Rust Basics (variables, types, functions, loops, ownership, borrowing, structs, enums)
- **Days 21–40:** Core Rust (`Option`/`Result`, `?`, `Vec`, `HashMap`, generics, traits, lifetimes, iterators)
- **Days 41–80:** Production Rust (testing, smart pointers, threads/channels, file/JSON I/O, async/await, APIs, rate limiting, retries)
- **Days 81–100:** AI Engineering Building Blocks (prompt templates, tool schemas, MCP JSON-RPC, RAG chunking/scoring, planner/executor/reviewer, evals)
- **Post-100:** 4 Full Agentic Capstone Projects

---

## 2. Theory of Each Component
- **Variables & Mutability:** `let` is immutable by default; `let mut` allows mutation; shadowing rebinds and can change types.
- **Loops & Control Flow:** `for` (ranges/iterators), `while` (condition), `loop` (infinite/break), and `match` (exhaustive branching).
- **Ownership & Borrowing:** Single owner per value; `&T` borrows read-only; `&mut T` grants exclusive mutable access—preventing data races at compile time.
- **Structs, Enums & `Result`:** Model domain state (`AgentStep`, `WorkflowState`) and handle errors explicitly without exceptions.
- **Traits & Generics:** Define shared interfaces so real LLMs and deterministic test mocks swap cleanly.

See [../FUNDAMENTALS.md](../FUNDAMENTALS.md) for code examples of each concept.

---

## 3. The Flow (How Everything Connects)
```text
Fundamentals (Variables, Loops, Ownership)
   └─► Safe Data & Errors (Structs, Enums, Result, Traits)
          └─► Async, JSON & I/O (Serde, Channels, HTTP, Retries)
                 └─► AI Building Blocks (Tools, MCP, RAG, Guards)
                        └─► 4 Agentic Capstones
```

---

## 4. The Practicals (`days/day001` – `days/day100`)
Every day has its own folder with `README.md` (theory + steps) and `main.rs` (code + `#[test]`):
```bash
cd days/day001
rustc --test main.rs -o /tmp/day001_test && /tmp/day001_test
rustc main.rs -o /tmp/day001 && /tmp/day001
```

---

## 5. The 4 Agentic Capstones (`projects/`)
Run all 4 together with `cargo test --workspace`:
1. **`day85_ai_agent`** — Tool-calling agent loop with step and unknown-tool guards
2. **`day92_mcp_server`** — JSON-RPC 2.0 stdio MCP server (`initialize`, `tools/list`, `tools/call`)
3. **`day100_rag_assistant`** — Document chunk retrieval & grounded Q&A
4. **`day104_multi_agent_orchestrator`** — Planner → Executor → Reviewer workflow with human approval gate
