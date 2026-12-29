# Day 002: Variables & Mutability

**Goal:** know when a value can change, and why Rust makes you say so.

## Theory
- `let x = 5;` creates an **immutable** binding. Assigning to it again is a compile error, not a runtime bug.
- `let mut x = 5;` allows `x = 6;` later. `mut` is a signal to the reader: this value changes, watch it.
- Types are inferred where they can be (`let port = 8080;` is `i32`), and written where you want a specific one (`let mut total: u64 = 0;`).
- `x += 1` works only on a `mut` binding. Rust has no `++`.

```rust
let host = "10.0.0.1";
let mut port = 8080;
port = 8443;      // fine
// host = "x";    // error[E0384]: cannot assign twice to immutable variable
```

## Code in `main.rs`
- `attempts_until_success` keeps a mutable counter in a `while` loop (loops get their own day on Day 8).
- `total_bytes` sums packet sizes into a `u64` so a large total can't overflow.

## Exercise
Write `total_bytes(&[u32]) -> u64` with one `let mut` accumulator. Then remove the `mut` and read the compiler error: it tells you exactly which line needs it.

Hint: `u64::from(size)` widens a `u32` with no risk of losing data.

## Run it
```bash
cd days/day002
rustc --edition 2021 --test main.rs -o /tmp/day002_test && /tmp/day002_test
rustc --edition 2021 main.rs -o /tmp/day002 && /tmp/day002
```
