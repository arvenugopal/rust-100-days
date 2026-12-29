# Day 009: Ownership Basics

**Goal:** understand the rule that replaces a garbage collector.

## Theory
Three rules:
1. Each value has one **owner**.
2. There is one owner at a time.
3. When the owner goes out of scope, the value is **dropped** and its memory freed.

- `String::from("x")` allocates on the heap; the `String` variable owns that memory.
- Passing a `String` to a function **moves** ownership into it. The caller can't use it afterwards: the compiler says `borrow of moved value`.
- A function can hand ownership back by returning the value.
- `.clone()` makes a full copy with its own owner. It costs an allocation, so use it on purpose, not to quiet the compiler.
- Next: Day 10 covers moves vs copies, Day 11 shows how to lend a value without giving it away.

## Code in `main.rs`
- `consume_and_count(log: String)` takes ownership and drops the log when it returns.
- `append_suffix(name, suffix)` takes ownership, changes the value and returns it.
- `scope_demo` records when a value inside an inner `{ }` block is dropped.

## Exercise
Write `make_config_line(key, value) -> String` that returns `"theme=dark"`. Then, in `main`, uncomment `println!("{log}")` after `consume_and_count(log)` and read the error: it points at the line where `log` moved.

## Run it
```bash
cd days/day009
rustc --edition 2021 --test main.rs -o /tmp/day009_test && /tmp/day009_test
rustc --edition 2021 main.rs -o /tmp/day009 && /tmp/day009
```
