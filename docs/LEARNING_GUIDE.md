# Beginner's Learning Guide — 100 Days of Rust

## 1. Course Structure
- **Days 1–20:** Basics (Cargo, variables, types, functions, loops, ownership, borrowing, slices, structs, enums, `match`)
- **Days 21–45:** Core Rust (`Option`, modules, `Result` and `?`, collections, generics, traits, lifetimes, closures, iterators, tests)
- **Days 46–60:** Systems Rust (smart pointers, threads, channels, files, CLI args, JSON, patterns)
- **Days 61–70:** Async & Services (async/await, timeouts, logging, HTTP, routing, auth, rate limiting, retries)
- **Days 71–100:** AI Engineering (agent building blocks, MCP servers, RAG, planner/executor/reviewer, evals, metrics)
- **Capstones:** four complete projects in `projects/`

---

## 2. Theory of Each Component
- **Variables & Mutability:** `let` is immutable by default; `let mut` allows mutation; shadowing rebinds and can change types.
- **Loops & Control Flow:** `for` (ranges/iterators), `while` (condition), `loop` (infinite/break), and `match` (exhaustive branching).
- **Ownership & Borrowing:** Single owner per value; `&T` borrows read-only; `&mut T` grants exclusive mutable access—preventing data races at compile time.
- **Structs, Enums & `Result`:** Model domain state (`AgentStep`, `WorkflowState`) and handle errors explicitly without exceptions.
- **Traits & Generics:** Define shared interfaces so real LLMs and deterministic test mocks swap cleanly.

See [../FUNDAMENTALS.md](../FUNDAMENTALS.md) for code examples of each concept, or the [one-page cheat sheet](https://arvenugopal.github.io/rust-100-days/fundamentals.html).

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
rustc --edition 2021 --test main.rs -o /tmp/day001_test && /tmp/day001_test
rustc --edition 2021 main.rs -o /tmp/day001 && /tmp/day001
```

---

## 5. The 4 Agentic Capstones (`projects/`)
Run all 4 together with `cargo test --workspace`:
1. **`day85_ai_agent`**: tool-calling agent loop; tool results go back to the model; unknown-tool and step-budget guards
2. **`day92_mcp_server`**: MCP server over stdio with `serde_json` (`initialize`, `ping`, `tools/list`, `tools/call`)
3. **`day100_rag_assistant`**: overlapping chunks, cosine similarity, top-k and cited grounded prompts
4. **`day96_multi_agent_orchestrator`**: planner, executor, reviewer workflow with a human approval gate
