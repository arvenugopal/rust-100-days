# Day 005: Tuples & Arrays

**Goal:** group values without defining a type yet.

## Theory
- A **tuple** holds a fixed number of values that can differ in type: `(String, u16)`. Read fields with `.0`, `.1`, or destructure: `let (host, port) = pair;`.
- Functions return several values as a tuple: `fn min_max(..) -> (u32, u32)`.
- An **array** holds a fixed number of values of one type: `[u8; 4]`. Its length is part of its type. `[0u8; 4]` repeats a value.
- Indexing past the end of an array panics, so Rust never reads memory it shouldn't.
- Arrays destructure too: `let [a, b, c, d] = octets;`.
- When the length isn't known at compile time, use `Vec<T>` (Day 28) or a slice (Day 14).

## Code in `main.rs`
- `split_endpoint("db:5432")` returns `("db", 5432)` as a tuple.
- `dotted_quad([10, 0, 0, 254])` formats an IPv4 address from four octets.
- `min_max` walks a `[u32; 5]` and returns both ends as a tuple.

## Exercise
Write `dotted_quad(octets: [u8; 4]) -> String` using array destructuring. Then write `min_max` for five latency samples and return `(min, max)`.

## Run it
```bash
cd days/day005
rustc --edition 2021 --test main.rs -o /tmp/day005_test && /tmp/day005_test
rustc --edition 2021 main.rs -o /tmp/day005 && /tmp/day005
```
