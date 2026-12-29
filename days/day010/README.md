# Day 010: Move Semantics

**Goal:** know which assignments move a value and which copy it.

## Theory
- `let s2 = s1;` with a `String` **moves**: only the pointer, length and capacity are copied, and `s1` becomes unusable. No two owners ever free the same memory.
- Types that implement **`Copy`** are duplicated instead: all integers, floats, `bool`, `char`, and tuples or arrays made only of `Copy` types. After `let b = a;`, both stay valid.
- `String`, `Vec<T>` and `Box<T>` own heap memory, so they move.
- `for item in vec` moves each element out of the Vec. You can then push it somewhere else with no clone.
- Moves are cheap. They never copy the heap data.

## Code in `main.rs`
- `copy_demo` shows a `u32` still usable after assignment.
- `split_by_prefix(names, "a")` takes a `Vec<String>` of names, moves each String into one of two new Vecs, and returns both.
- `tag(owner, id)` moves a String into a tuple.

## Exercise
Write `split_by_prefix(names: Vec<String>, prefix: &str) -> (Vec<String>, Vec<String>)` without calling `.clone()`. If you find yourself cloning, look at how you're looping.

## Run it
```bash
cd days/day010
rustc --edition 2021 --test main.rs -o /tmp/day010_test && /tmp/day010_test
rustc --edition 2021 main.rs -o /tmp/day010 && /tmp/day010
```
