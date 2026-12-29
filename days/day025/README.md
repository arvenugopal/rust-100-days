# Day 025: Result<T, E>

**Goal:** return errors as values that callers must handle.

## Theory
- `Result<T, E>` is `Ok(value)` or `Err(error)`. Use it for failures you expect: bad input, missing files, timeouts.
- `panic!` is for bugs, where the program reached a state that should be impossible.
- The error type `E` can be anything. An enum that lists each failure (`MissingSlash`, `BadAddress`, `BadPrefix`) lets callers react to each one.
- Handle with `match`, or use combinators: `map`, `map_err`, `and_then`, `unwrap_or`, `ok()`.
- `is_ok()` / `is_err()` check without unpacking. `matches!(r, Err(CidrError::BadAddress(_)))` checks the variant in tests.
- Day 26 shortens all the `match`/`return Err` lines here with `?`.

## Code in `main.rs`
- `parse_cidr("10.0.0.0/24")` returns `Ok(([10, 0, 0, 0], 24))` or one of three errors, written out longhand with `match`.
- `prefix_len_or_zero` uses `map` and `unwrap_or`.
- `partition_cidrs` sorts a list into the ones that parsed and messages for the rest.

## Exercise
Write `partition_cidrs(list) -> (good, bad)`, where `bad` holds messages like `x/1: BadAddress("x")`. Then rewrite `parse_cidr` yourself after reading Day 26.

## Run it
```bash
cd days/day025
rustc --edition 2021 --test main.rs -o /tmp/day025_test && /tmp/day025_test
rustc --edition 2021 main.rs -o /tmp/day025 && /tmp/day025
```
