# Day 037: Lifetimes Basics

**Goal:** tell the compiler how long a returned reference is valid.

## Theory
- A **lifetime** is the span in which a reference is valid. The borrow checker makes sure no reference outlives its data.
- Most lifetimes are inferred (**elision**). With one reference input, the output borrows from it: `fn first_line(text: &str) -> &str`.
- With two or more reference inputs, write which one the output comes from:
  ```rust
  fn longer<'a>(a: &'a str, b: &'a str) -> &'a str
  ```
  The result is valid as long as both inputs are.
- Only annotate the inputs the output really borrows from: `fn value_for<'c>(config: &'c str, key: &str) -> Option<&'c str>`.
- `'static` means "lives for the whole program": string literals are `&'static str`.
- Lifetimes never change how long data lives; they only describe it so the compiler can check you.

## Code in `main.rs`
- `longer` returns one of two inputs.
- `value_for` returns a slice of `config` only.
- `matching_lines` returns slices of the original log with no copying.
- `main` shows why a reference from `longer` can't escape an inner block.

## Exercise
Write `matching_lines<'a>(log: &'a str, needle: &str) -> Vec<&'a str>`. Then remove `'a` and read the compiler's explanation of what it can't work out.

## Run it
```bash
cd days/day037
rustc --edition 2021 --test main.rs -o /tmp/day037_test && /tmp/day037_test
rustc --edition 2021 main.rs -o /tmp/day037 && /tmp/day037
```
