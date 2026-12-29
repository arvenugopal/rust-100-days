# Day 004: Scalar Types

**Goal:** pick the right number type and handle overflow on purpose.

## Theory
- **Integers:** signed `i8` to `i128`, unsigned `u8` to `u128`, plus `isize`/`usize` (pointer-sized, used for indexes and lengths). Default is `i32`.
- **Floats:** `f64` (default) and `f32`. Compare floats with a tolerance, not `==`.
- **`bool`** is `true`/`false`. **`char`** is a Unicode scalar value, 4 bytes, written with single quotes: `'✓'`.
- **Overflow:** in a debug build `255u8 + 1` panics; in release it wraps. Say what you mean instead:
  - `checked_add` returns `Option` (`None` on overflow),
  - `wrapping_add` wraps around,
  - `saturating_add` stops at the max.
- `as` converts between number types and can truncate. `u64::from(x)` only compiles when no data can be lost.

## Code in `main.rs`
- `withdraw(balance, amount)` uses `checked_sub`, so taking out more than the balance gives `None` instead of wrapping round to a huge number. (`Option` gets its own day on Day 21.)
- `factorial(n)` uses `checked_mul` and returns `None` once the result no longer fits in a `u64` (21! is too big).
- `percentage` converts to `f64` for a readable result.

## Exercise
Write `factorial(n: u32) -> Option<u64>`. 5! is 120, 20! still fits, 21! must give `None`. Then try it with plain `*` and a debug build, and watch it panic.

## Run it
```bash
cd days/day004
rustc --edition 2021 --test main.rs -o /tmp/day004_test && /tmp/day004_test
rustc --edition 2021 main.rs -o /tmp/day004 && /tmp/day004
```
