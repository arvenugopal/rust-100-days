# Day 074: Tool Registry

**Goal:** keep every tool behind one trait in a registry, so the program can list tools, look them up by name and call them safely.

## Theory
- An agent has many tools, and the model picks one **by name**. A registry maps names to tool objects so that lookup and calling happen in one place.
- A trait (`Tool`) gives every tool the same shape: a name, a description for the model, and a `call` method. The registry stores `Box<dyn Tool>`, so tools of different types live together.
- Unknown names are normal (models make mistakes). Return an error message the model can read and correct, not a panic.
- Refuse to register two tools with the same name; a silent replacement is a hard bug to find.
- The registry's `describe` output is what goes into the model's prompt or tool list, so its order should be stable (a `BTreeMap` sorts by name).
- Each tool still checks its own arguments (Day 73); the registry only finds it.

## Code in `main.rs`
- `Tool` is the trait; `Add`, `Multiply` and `WordCount` implement it and parse their own arguments.
- `Registry` registers, lists, describes and calls tools, returning `Err` for unknown names and duplicates.
- `main` builds a registry and makes a few calls, including two that fail.

## Exercise
Write a `Reverse` tool that reverses the `text` argument by characters, register it, and add a test that `describe()` lists it in alphabetical order with the others.

## Run it
```bash
cd days/day074
rustc --edition 2021 --test main.rs -o /tmp/day074_test && /tmp/day074_test
rustc --edition 2021 main.rs -o /tmp/day074 && /tmp/day074
```
