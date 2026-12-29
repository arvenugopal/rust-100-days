# Day 011: Borrowing (&T)

**Goal:** let a function read a value without taking it.

## Theory
- `&value` creates a **shared reference**, a borrow. The function reads through it; the owner keeps the value.
- A reference never outlives its owner. The compiler checks this, so a dangling pointer can't exist.
- Any number of shared references can exist at the same time. Nobody can change the value while they do.
- Parameter types: take `&str` rather than `&String`, and `&[T]` rather than `&Vec<T>`. Both accept more kinds of input (Days 13 and 14).
- Calling methods borrows automatically: `log.len()` is `String::len(&log)`.

```rust
let log = String::from("ERROR x");
let n = count_level(&log, "ERROR"); // lend
println!("{log}");                  // still ours
```

## Code in `main.rs`
- `count_level(&log, "ERROR")` counts matching lines and leaves `log` with the caller, so it can be lent again.
- `longest_name_len(&names)` borrows a whole list of Strings.

## Exercise
Write `all_start_with(names: &[String], prefix: &str) -> bool`. It must not take ownership of the list: after the call, `main` still prints it.

## Run it
```bash
cd days/day011
rustc --edition 2021 --test main.rs -o /tmp/day011_test && /tmp/day011_test
rustc --edition 2021 main.rs -o /tmp/day011 && /tmp/day011
```
