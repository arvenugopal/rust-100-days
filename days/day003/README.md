# Day 003: Shadowing & Constants

**Goal:** tell `const`, `mut` and shadowing apart.

## Theory
- **`const`** is fixed at compile time, needs a type, and can live outside functions: `const MAX_QUANTITY: u32 = 100;`.
- **Shadowing** is a new `let` with the same name. The old value is gone from view; the new one can have a different type. It's common when cleaning input step by step: text, then trimmed text, then a number.
- **`mut`** changes a value in place and can never change its type. Shadowing creates a new binding each time, and every step stays immutable.
- The last expression in a function, with no semicolon, is its return value.

```rust
let qty = " 12 ";          // &str
let qty: u32 = qty.trim().parse().unwrap_or(1); // now u32
```

## Code in `main.rs`
- `parse_quantity` trims, parses, falls back to `DEFAULT_QUANTITY`, and caps at `MAX_QUANTITY`.
- `username` trims, lowercases and turns spaces into underscores, shadowing `name` at each step.

## Exercise
Write `username("  Asha Rao ")` so it returns `"asha_rao"`. Use shadowing, no `mut`.

Hint: `trim()`, `to_lowercase()`, `replace(' ', "_")`.

## Run it
```bash
cd days/day003
rustc --edition 2021 --test main.rs -o /tmp/day003_test && /tmp/day003_test
rustc --edition 2021 main.rs -o /tmp/day003 && /tmp/day003
```
