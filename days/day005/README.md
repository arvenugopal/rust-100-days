# Day 005: Tuples & Arrays

**Goal:** group values without defining a type yet.

## Theory
- A **tuple** holds a fixed number of values that can differ in type: `(String, u32)`. Read fields with `.0`, `.1`, or destructure: `let (first, last) = pair;`.
- Functions return several values as a tuple: `fn min_max(..) -> (u32, u32)`.
- An **array** holds a fixed number of values of one type: `[u32; 3]`. Its length is part of its type. `[0u32; 3]` repeats a value.
- Indexing past the end of an array panics, so Rust never reads memory it shouldn't.
- Arrays destructure too: `let [major, minor, patch] = parts;`.
- When the length isn't known at compile time, use `Vec<T>` (Day 28) or a slice (Day 14).

## Code in `main.rs`
- `split_name("Asha Rao")` returns `("Asha", "Rao")` as a tuple.
- `version([1, 4, 2])` formats a version string from an array.
- `min_max` walks five temperatures and returns the lowest and highest as a tuple.

## Exercise
Write `version(parts: [u32; 3]) -> String` using array destructuring. Then write `min_max` for five temperatures and return `(min, max)`.

## Run it
```bash
cd days/day005
rustc --edition 2021 --test main.rs -o /tmp/day005_test && /tmp/day005_test
rustc --edition 2021 main.rs -o /tmp/day005 && /tmp/day005
```
