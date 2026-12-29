# `rust-100-days`

**Live Web View:** https://arvenugopal.github.io/rust-100-days/

## Description

A structured **100 Days of Rust** learning repository taking learners from Rust fundamentals (ownership, traits, async) all the way to building **AI Agents**, **MCP (Model Context Protocol) Servers**, and **RAG (Retrieval-Augmented Generation)** projects in Rust.

## Objective

Give learners a clear, hands-on daily path with runnable Cargo projects and tests—no fluff, just practical Rust leading to real AI engineering systems.

---

## Roadmap Overview

| Days | Track | Focus |
|---|---|---|
| **1–20** | Basics | Variables, ownership, borrowing, structs, enums, `match` |
| **21–40** | Core Rust | `Result`/`Option`, generics, traits, `Vec`/`HashMap`, iterators |
| **41–60** | Async & I/O | `tokio`, channels, `serde_json`, CLI tools, HTTP clients |
| **61–80** | Production Rust | Testing, error crates, `axum` APIs, observability |
| **81–90** | **AI Agents** | Tool-calling agent loop, step/budget guards ([`day85_ai_agent`](projects/day85_ai_agent)) |
| **91–95** | **MCP Servers** | JSON-RPC 2.0 over stdio ([`day92_mcp_server`](projects/day92_mcp_server)) |
| **96–100** | **RAG Projects** | Chunking, vector similarity, grounded Q&A ([`day100_rag_assistant`](projects/day100_rag_assistant)) |
| **Post-100** | **4 Agentic Capstones** | AI Agent, MCP Server, RAG Assistant, and Multi-Agent Orchestrator ([`day104_multi_agent_orchestrator`](projects/day104_multi_agent_orchestrator)) |

See [docs/LEARNING_GUIDE.md](docs/LEARNING_GUIDE.md) for the step-by-step beginner guide, [CURRICULUM.md](CURRICULUM.md) for the 100-day list, and [FUNDAMENTALS.md](FUNDAMENTALS.md) for core Rust theory.

---

## Quick Start

```bash
cargo test --workspace
cargo run -p day85_ai_agent
cargo run -p day100_rag_assistant
```

Licensed under Apache-2.0.
