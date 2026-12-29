# Day 001: Hello Rust & Cargo

**Goal:** install the toolchain, run a program, and know what `rustc` and `cargo` each do.

## Theory
- **`rustup`** installs and updates Rust. **`rustc`** compiles one file. **`cargo`** is the build tool and package manager you use for real projects: `cargo new app`, `cargo run`, `cargo test`, `cargo build --release`.
- Every program starts at `fn main()`. Rust compiles ahead of time to a native binary, with no runtime or garbage collector.
- `println!` and `format!` are **macros** (the `!`). They check the format string at compile time: `{name}` captures a variable, `{}` uses the `Display` form, `{:?}` the `Debug` form.
- Functions declare parameter and return types: `fn greeting(name: &str) -> String`. `&str` is borrowed text, `String` is owned text. Day 13 and Day 9 explain why that matters.

```bash
rustup --version && rustc --version && cargo --version
cargo new hello && cd hello && cargo run
```

## Code in `main.rs`
- `greeting(name)` builds a `String` with `format!`.
- `banner(text, width, fill)` centres text in a line of fill characters.
- The `tests` module runs only under `--test` (or `cargo test`). `assert_eq!` fails the test if the two sides differ.

## Exercise
Write `banner` yourself before reading mine: centre `"hi"` in 6 characters of `*` to get `**hi**`. When the padding is odd, put the extra character on the right. If the text is already too wide, return it unchanged.

Hint: count characters with `text.chars().count()`, not `text.len()`, which counts bytes.

## Run it
```bash
cd days/day001
rustc --edition 2021 --test main.rs -o /tmp/day001_test && /tmp/day001_test
rustc --edition 2021 main.rs -o /tmp/day001 && /tmp/day001
```
