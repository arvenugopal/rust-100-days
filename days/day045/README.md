# Day 045: Doc Tests

## 1. Theory & Explanation
**Doc Tests** is a core building block in Rust. Understanding how Rust enforces safety, types, and zero-cost abstractions here prepares you for building reliable systems, AI agents, MCP servers, and RAG pipelines.

## 2. Practical Exercise (`main.rs`)
Open `main.rs` in this folder, review `solve(input)` and `tests::test_day_045`, and experiment by modifying the logic and assertions.

## 3. Steps to Run on Your Laptop
1. Open your terminal and navigate to this day's folder:
   ```bash
   cd days/day045
   ```
2. Run the unit test:
   ```bash
   rustc --edition 2021 --test main.rs -o /tmp/day045_test && /tmp/day045_test
   ```
3. Compile and run the program:
   ```bash
   rustc --edition 2021 main.rs -o /tmp/day045 && /tmp/day045
   ```
