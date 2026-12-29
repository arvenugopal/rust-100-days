# Day 027: Custom Error Enums

**Goal:** design an error type that callers and logs can both use.

## Theory
- One enum per operation lists every failure, each variant carrying its details: `OutOfStock { requested, available }`.
- Implement three traits:
  - `Display`: the message people read,
  - `std::error::Error`: so it works with `Box<dyn Error>` and error-reporting tools; `source()` returns the underlying cause,
  - `From<LowerError>`: so `?` converts automatically.
- Callers can branch on variants, for example to decide whether to retry.
- In real projects the `thiserror` crate derives all of this from attributes; `anyhow` suits applications that only report errors.

## Code in `main.rs`
- `OrderError` has three variants, one wrapping a `ParseIntError`.
- `place(item, quantity, stock)` checks the menu, parses the quantity with `?`, and checks stock.
- `main` prints each error and its `source()` cause.
- `run` shows `Box<dyn Error>` accepting your error type through `?`.

## Exercise
Write `is_retryable(&OrderError) -> bool`: only a stock problem might clear later. Use `matches!` with `{ .. }` to ignore the fields.

## Run it
```bash
cd days/day027
rustc --edition 2021 --test main.rs -o /tmp/day027_test && /tmp/day027_test
rustc --edition 2021 main.rs -o /tmp/day027 && /tmp/day027
```
