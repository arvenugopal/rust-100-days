# Day 007: If/Else Expressions

**Goal:** use `if` as a value, not only as a branch.

## Theory
- Conditions must be `bool`. `if count { .. }` with an integer doesn't compile; write `if count > 0`.
- `if` is an **expression**, so it can sit on the right of `let`. Both branches then need the same type:
  ```rust
  let result = if score >= 50 { "passed" } else { "failed" };
  ```
- `else if` chains are checked top to bottom, and the first true branch wins. Put the narrowest condition first.
- Ranges read well in conditions: `(13..20).contains(&age)` means 13 up to 19.
- Long chains over one value usually read better as `match` (Day 20).

## Code in `main.rs`
- `grade` turns a score into A, B, C or F with an `else if` chain.
- `result_line` picks "passed" or "failed" with `if` as a value.
- `age_group` sorts an age into child, teen, adult or senior.

## Exercise
Write `age_group(age: u32) -> &'static str`. Test the edges: 12, 13, 19, 20, 59, 60.

## Run it
```bash
cd days/day007
rustc --edition 2021 --test main.rs -o /tmp/day007_test && /tmp/day007_test
rustc --edition 2021 main.rs -o /tmp/day007 && /tmp/day007
```
