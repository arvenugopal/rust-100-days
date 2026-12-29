# Day 003: Shadowing & Constants

**Goal:** tell `const`, `mut` and shadowing apart.

## Theory
- **`const`** is fixed at compile time, needs a type, and can live outside functions: `const DEFAULT_MTU: u32 = 1500;`.
- **Shadowing** is a new `let` with the same name. The old value is gone from view; the new one can have a different type. It's common when cleaning input step by step: text, then trimmed text, then a number.
- **`mut`** changes a value in place and can never change its type. Shadowing creates a new binding each time, and every step stays immutable.
- The last expression in a function, with no semicolon, is its return value.

```rust
let mtu = " 9000 ";          // &str
let mtu: u32 = mtu.trim().parse().unwrap_or(1500); // now u32
```

## Code in `main.rs`
- `parse_mtu` trims, parses, falls back to `DEFAULT_MTU`, and caps at `JUMBO_MTU`.
- `normalise_hostname` trims, lowercases and drops a trailing dot, shadowing `name` at each step.

## Exercise
Write `normalise_hostname("  Core-SW01.Example.COM. ")` so it returns `"core-sw01.example.com"`. Use shadowing, no `mut`.

Hint: `trim()`, `to_lowercase()`, `trim_end_matches('.')`.

## Run it
```bash
cd days/day003
rustc --edition 2021 --test main.rs -o /tmp/day003_test && /tmp/day003_test
rustc --edition 2021 main.rs -o /tmp/day003 && /tmp/day003
```
