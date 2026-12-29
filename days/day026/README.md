# Day 026: The ? Operator

**Goal:** pass errors up the call chain with one character.

## Theory
- `let n = text.parse::<u32>()?;` means: if it's `Err`, return that error from this function now; if `Ok`, give me the value.
- `?` only works in a function that returns `Result` (or `Option`, for `?` on Options).
- `?` calls `From::from` on the error, so a `ParseIntError` turns into your `ConfigError` if you implement `From<ParseIntError> for ConfigError`.
- `ok_or` / `ok_or_else` turn an `Option` into a `Result` so you can use `?` on it with a real error.
- Implement `Display` so errors read well: `println!("error: {e}")`.
- In `main`, return `Result<(), Box<dyn std::error::Error>>` to use `?` there too.

## Code in `main.rs`
- `get(text, key)` finds a `key=value` line or returns `MissingKey`.
- `load_profile` reads three keys with `?` on each; a bad number converts through `From<ParseIntError>`.
- `extension_of("a.tar.gz")` uses `?` on an Option.

## Exercise
Write `sum_csv("10, 20, 30") -> Result<u64, ParseIntError>`. The first bad number must fail the whole sum, using `?` inside the loop.

## Run it
```bash
cd days/day026
rustc --edition 2021 --test main.rs -o /tmp/day026_test && /tmp/day026_test
rustc --edition 2021 main.rs -o /tmp/day026 && /tmp/day026
```
