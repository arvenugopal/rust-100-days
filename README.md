# `rust-100-days`

**Live Web View:** https://arvenugopal.github.io/rust-100-days/
**Cheat sheet:** https://arvenugopal.github.io/rust-100-days/fundamentals.html

## Description

A **100 Days of Rust** series that goes from the basics (ownership, borrowing, structs, enums) to building **AI agents**, **MCP (Model Context Protocol) servers** and **RAG (Retrieval-Augmented Generation)** pipelines in Rust.

## Objective

One topic a day, each with short theory, an exercise, and working code with tests. No fluff: small programs you can run, break and fix, building up to four real capstones.

---

## Roadmap

| Days | Track | Topics |
|---|---|---|
| **1–20** | Basics | Cargo, variables, types, functions, control flow, ownership, borrowing, slices, structs, enums, `match` |
| **21–45** | Core Rust | `Option`, modules, `Result` and `?`, custom errors, `Vec`/`String`/`HashMap`/`HashSet`, generics, traits, lifetimes, closures, iterators, testing |
| **46–60** | Systems Rust | `Box`/`Rc`/`RefCell`/`Arc`/`Mutex`, threads, channels, files, CLI args, env vars, JSON, design patterns |
| **61–70** | Async & Services | async/await, futures, async channels, timeouts, logging, HTTP, routing, auth, rate limiting, retries |
| **71–80** | **AI Agent Building Blocks** | Prompt templates, token budgets, tool schemas and registry, mock LLM, agent loop, step guards, prompt-injection defence, secret redaction, audit hashing |
| **81–85** | **MCP Servers** | JSON-RPC init, `tools/list`, `tools/call`, schema validation, error codes |
| **86–92** | **RAG** | Chunking, stopwords, term frequency, cosine scoring, top-k, grounded prompts, citations |
| **93–100** | **Multi-Agent & Ops** | Planner, executor, reviewer, approval gate, rollback, evals, metrics, review |

Status: days 1–20 have full lessons. Days 21–100 are being written in batches; until then their folders hold placeholders.

## The 4 capstones

| Capstone | Folder | What it shows |
|---|---|---|
| 1. Tool-calling AI agent | [`projects/day85_ai_agent`](projects/day85_ai_agent) | `Model` trait, tool registry, real calculator parser, tool results fed back to the model, step budget |
| 2. MCP server | [`projects/day92_mcp_server`](projects/day92_mcp_server) | JSON-RPC 2.0 over stdio with `serde_json`: `initialize`, `ping`, `tools/list`, `tools/call`, proper ids and error codes |
| 3. RAG assistant | [`projects/day100_rag_assistant`](projects/day100_rag_assistant) | Overlapping chunks, tokenizer, TF vectors, cosine similarity, top-k, cited grounded prompt |
| 4. Multi-agent orchestrator | [`projects/day96_multi_agent_orchestrator`](projects/day96_multi_agent_orchestrator) | Planner, executor, reviewer workflow with a human approval gate |

---

## Quick start

```bash
# capstones (a Cargo workspace)
cargo test --workspace
cargo run -p day85_ai_agent
cargo run -p day100_rag_assistant

# one day's lesson (single file, no Cargo needed)
cd days/day001
rustc --edition 2021 --test main.rs -o /tmp/day001_test && /tmp/day001_test
rustc --edition 2021 main.rs -o /tmp/day001 && /tmp/day001

# every day at once, as CI does
./scripts/test-days.sh
```

## Learning material

- [FUNDAMENTALS.md](FUNDAMENTALS.md): tools, commands and every core language feature with short examples (also as a [one-page cheat sheet](https://arvenugopal.github.io/rust-100-days/fundamentals.html)).
- [CURRICULUM.md](CURRICULUM.md): the full 100-day list.
- [docs/LEARNING_GUIDE.md](docs/LEARNING_GUIDE.md): how to work through the series.

## About me

I'm **Venugopal A.R.** (Venugopal Athiur Ramachandran), Chief Cloud Architect, AI Automation, based in Chennai. I've been in IT since 2003, about 22 years, with HP, IBM and Cisco among others. I started in networking (CCIE Routing & Switching and Security, now Emeritus) and moved into cloud and AI: AWS, Azure, GCP, OpenStack and OpenShift, then Generative AI, ML, DevOps, AIOps, LLMOps and MLOps. I'm writing this series to take Rust from the basics to the AI systems I build: agents, MCP servers and RAG.

### Publications and projects

- [**FDE Pilot Kit**](https://github.com/arvenugopal/fde-pilot-kit): a forward deployed engineer handbook and toolkit, 56 chapters and 24 hands-on labs across AWS, Azure and GCP, built on Lilyan Aldimashki's FDE Interview Handbook.
- **From Packets to GPUs: AI Infrastructure for Network Engineers**: my book for network engineers moving into AI infrastructure. Draft in progress, coming soon.
- **Production LLMOps**: a hands-on guide to running LLM systems in production, built on code from my own repositories. Draft in progress, coming soon.
- [**AI GPU Data Centre Design**](https://github.com/arvenugopal/ai-gpu-datacenter-hld): high-level and low-level design for a GPU cluster on NVIDIA DGX B200, with the NVIDIA software stack and cost per GPU-hour.
- [**100 Days of Rust**](https://github.com/arvenugopal/rust-100-days): this series, from Rust basics to AI agents, MCP servers and RAG.
- [**piiscrub**](https://github.com/arvenugopal/piiscrub): a Rust tool that redacts personal data from text before it goes to an LLM.
- **Blood language work**: ports and agent tools in Blood, the new systems language. Coming soon.

## License

Licensed under the [Apache License 2.0](LICENSE).
