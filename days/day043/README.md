# Day 043: Unit Tests (#[test])

**Goal:** write unit tests next to the code they check, and run them with `rustc --test` or `cargo test`.

## Theory
- A test is a function marked `#[test]`. It passes if it returns normally and fails if it panics.
- Put tests in a `mod tests` with `#[cfg(test)]` on it. That module is only compiled when you build for tests, so it adds nothing to your program.
- `use super::*;` inside `mod tests` brings in everything from the file above, private functions included. Rust lets you test private code.
- `rustc --test main.rs` builds a test runner instead of your `main`. With Cargo it's `cargo test`.
- Run a subset by name: `./test_binary stack` runs only tests whose names contain `stack`. `cargo test stack` does the same.
- Give tests names that say what they check, such as `pop_on_empty_returns_none`. A failing name should tell you what broke.
- Test the normal case, the edges (empty, zero, one item, the largest value) and the error paths.

## Code in `main.rs`
- `is_leap_year` follows the calendar rules: every 4 years, except centuries, except every 400 years.
- `Stack<T>` is a small stack with `push`, `pop`, `peek`, `len` and `is_empty`.
- The `tests` module checks both, including the edge cases.

## Exercise
Add `fn clear(&mut self)` to `Stack` and write a test called `clear_empties_the_stack` that pushes three items, clears, and checks `is_empty()` and `pop() == None`. Then run only that test by name.

## Run it
```bash
cd days/day043
rustc --edition 2021 --test main.rs -o /tmp/day043_test && /tmp/day043_test
rustc --edition 2021 main.rs -o /tmp/day043 && /tmp/day043
```
