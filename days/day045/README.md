# Day 045: Doc Tests

**Goal:** write examples in doc comments that the test runner compiles and checks.

## Theory
- `///` comments document the item below them. `//!` documents the whole file or module. `cargo doc --open` turns them into web pages.
- A fenced code block in a doc comment is a **doc test**. `cargo test` compiles and runs it, so your examples can't go out of date without a failing test.
- Doc tests run from outside your crate, as a user would: they call your code as `crate_name::function`, and only `pub` items are reachable.
- Lines starting with `# ` inside the block run but are hidden in the docs. Use them for setup the reader doesn't need to see.
- Mark a block ` ```no_run ` to compile it without running, ` ```should_panic ` when it is meant to panic, and ` ```ignore ` or ` ```text ` when it isn't Rust to test.
- Doc tests belong to libraries. `cargo test` runs them for a `lib.rs` crate. A single binary file with `rustc --test` runs only the `#[test]` functions, so this lesson shows the two extra commands that run the doc tests on `main.rs` by building it as a library first.
- The common doc sections are `# Examples`, `# Errors` (when it returns `Result`), and `# Panics` (when it can panic).

## Code in `main.rs`
- `slugify` and `word_count` each have a doc comment with a `# Examples` block that is a doc test.
- `clamp_percent` shows a hidden setup line with `# `.
- The `#[test]` functions check the same functions the ordinary way.

## Exercise
Add a doc test to `word_count` for the empty string, then run the doc tests with the extra commands below and see it pass.

Extra commands for the doc tests (they build this file as a library called `day045` first):
```bash
rustc --edition 2021 --crate-type lib --crate-name day045 -A dead_code main.rs -o /tmp/libday045.rlib
rustdoc --edition 2021 --test main.rs --crate-name day045 --extern day045=/tmp/libday045.rlib
```

## Run it
```bash
cd days/day045
rustc --edition 2021 --test main.rs -o /tmp/day045_test && /tmp/day045_test
rustc --edition 2021 main.rs -o /tmp/day045 && /tmp/day045
```
