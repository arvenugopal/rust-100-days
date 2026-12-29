# Day 035: Default Trait Methods

**Goal:** give a trait useful behaviour that implementers get for free.

## Theory
- A trait method with a body is a **default method**. Implementers get it automatically and can override it.
- Default methods can call the required ones. Here, `call` validates input and then calls `run`, so every tool gets the same checks.
- Keep the required surface small (`name`, `run`) and build the rest as defaults (`description`, `max_input_len`, `call`).
- Override only what differs: `WordCount` changes `description` and `max_input_len`.
- This is the pattern behind the agent's tool registry in Capstone 1.

## Code in `main.rs`
- `Tool` has two required methods and three defaults.
- `Upper` uses every default; `WordCount` overrides two.
- `call` rejects empty or too-long input before `run` sees it.

## Exercise
Write a `Hostname` tool that only implements `name` and `run`: it trims and lowercases the input, and fails if the hostname contains spaces. Check that `call("   ")` fails through the default validation.

## Run it
```bash
cd days/day035
rustc --edition 2021 --test main.rs -o /tmp/day035_test && /tmp/day035_test
rustc --edition 2021 main.rs -o /tmp/day035 && /tmp/day035
```
