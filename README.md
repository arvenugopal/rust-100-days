# `rust-100-days`

**Live Web View:** https://arvenugopal.github.io/rust-100-days/
**Cheat sheet:** https://arvenugopal.github.io/rust-100-days/fundamentals.html

## Description

A **100 Days of Rust** series that goes from the basics (ownership, borrowing, structs, enums) to building **AI agents**, **MCP (Model Context Protocol) servers** and **RAG (Retrieval-Augmented Generation)** pipelines in Rust. Eight **bonus lessons** fill in basics beginners often miss, and a **Rust for AI** track after Day 100 builds a small neural text classifier from scratch.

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
| ★ bonus | **Basics, filled in** | From source to binary, reading compiler errors, number limits, stack and heap, Unicode, a mini CLI app, `macro_rules!`, `unsafe` with safe wrappers |
| **AI 01–14** | **Rust for AI** | Vectors, Rust with Python (PyO3), tokens, word weights, a neuron, activations, matrix multiply, gradient descent, a neural network, batching and padding, embeddings and masked pooling, checking against Python, measuring speed, saving a model |

Status: 122 lessons (100 days, 8 bonus lessons, 14 Rust for AI lessons), each with theory, an exercise and tests. The bonus and Rust for AI lessons are written for beginners and open with a short "Words to know" list in plain language.

## Bonus lessons (basics, filled in)

Each sits next to the day it belongs to, so you can take it in order:

| Lesson | Topic |
|---|---|
| [Day 001b](days/day001b) | From source file to running program: compiling, debug vs release |
| [Day 001c](days/day001c) | Reading compiler errors, and the ones you'll meet first |
| [Day 004b](days/day004b) | Numbers and their limits: overflow, casting, float precision, NaN |
| [Day 009b](days/day009b) | Memory: the stack and the heap, and why ownership exists |
| [Day 029b](days/day029b) | Unicode: bytes, chars and letters, safe slicing |
| [Day 054b](days/day054b) | Mini app: a grade report CLI with modules, files, a trait, streaming output and tests |
| [Day 060b](days/day060b) | Macros with `macro_rules!` |
| [Day 060c](days/day060c) | `unsafe` code and safe wrappers, including a C call |

## Rust for AI (after Day 100)

Fourteen lessons in [`ai/`](ai) that build one small model from nothing: a classifier that reads a short sentence and says whether it's positive or negative. Standard library only, except [AI 02](ai/ai02), which builds a real Python extension module with PyO3 in its own folder ([`ai/ai02/pybridge`](ai/ai02/pybridge)). [AI 12](ai/ai12) checks the Rust maths against an independent Python script, and CI runs that check on every push.

| Lesson | Topic |
|---|---|
| [AI 01](ai/ai01) | Why Rust for AI: numbers, vectors and the plan |
| [AI 02](ai/ai02) | Rust and Python together (PyO3, maturin) |
| [AI 03](ai/ai03) | Text to tokens |
| [AI 04](ai/ai04) | Learning word weights (naive Bayes) |
| [AI 05](ai/ai05) | A neuron (perceptron) |
| [AI 06](ai/ai06) | Activations, with numerically stable sigmoid and softmax |
| [AI 07](ai/ai07) | Tensors and matrix multiplication |
| [AI 08](ai/ai08) | Gradient descent |
| [AI 09](ai/ai09) | A neural network that learns XOR (backpropagation) |
| [AI 10](ai/ai10) | Batching and padding |
| [AI 11](ai/ai11) | Embeddings and masked pooling: the full text model |
| [AI 12](ai/ai12) | Checking against Python |
| [AI 13](ai/ai13) | Measuring speed |
| [AI 14](ai/ai14) | Putting it together, saving the model, and the Rust AI ecosystem |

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

# a Rust for AI lesson
cd ai/ai09
rustc --edition 2021 --test main.rs -o /tmp/ai09_test && /tmp/ai09_test
rustc --edition 2021 -O main.rs -o /tmp/ai09 && /tmp/ai09

# every day and AI lesson at once, as CI does
./scripts/test-days.sh
```

## Learning material

- [FUNDAMENTALS.md](FUNDAMENTALS.md): tools, commands and every core language feature with short examples (also as a [one-page cheat sheet](https://arvenugopal.github.io/rust-100-days/fundamentals.html)).
- [CURRICULUM.md](CURRICULUM.md): the full list: 100 days, bonus lessons and the Rust for AI track.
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
