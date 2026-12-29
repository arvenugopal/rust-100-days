# Day 008: Loops (loop, while, for)

**Goal:** pick the right loop and get a value out of it.

## Theory
- **`loop`** runs until `break`. `break value` makes the whole loop an expression, which suits retry logic.
- **`while cond`** runs while the condition holds.
- **`for x in ...`** walks a range (`1..=5` includes 5, `1..5` doesn't) or anything iterable. It's the default choice because it can't run past the end.
- **Labels** like `'racks:` let `break 'racks;` leave an outer loop from inside an inner one.
- `return` inside a loop leaves the whole function.

```rust
let n = loop {
    attempt += 1;
    if ok(attempt) { break attempt; }
};
```

## Code in `main.rs`
- `backoff_schedule` builds exponential backoff delays with a cap, using `while`.
- `first_success` uses `loop` and `break Some(..)` / `break None`.
- `first_free_port` scans a port range with `for` and returns early.
- `main` shows a labelled `break` across nested loops.

## Exercise
Write `first_free_port(start, end, used) -> Option<u16>` with a `for` over `start..=end`. Then write `backoff_schedule(100, 1000, 6)` so it returns `[100, 200, 400, 800, 1000, 1000]`.

Hint: `saturating_mul(2)` keeps the delay from overflowing on long schedules.

## Run it
```bash
cd days/day008
rustc --edition 2021 --test main.rs -o /tmp/day008_test && /tmp/day008_test
rustc --edition 2021 main.rs -o /tmp/day008 && /tmp/day008
```
