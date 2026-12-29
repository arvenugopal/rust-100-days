# Day 033: Generics in Structs

**Goal:** build containers that hold any type.

## Theory
- Structs take type parameters: `struct Ring<T> { items: VecDeque<T>, capacity: usize }`.
- Methods for every `T`: `impl<T> Ring<T> { .. }`.
- Methods for one concrete type only: `impl Ring<u32> { fn average(&self) .. }`. A `Ring<String>` simply doesn't have `average`.
- Several parameters: `struct Labeled<L, V>`. A method can introduce its own new parameter: `fn map_value<W>(self, f: impl FnOnce(V) -> W) -> Labeled<L, W>`.
- You already use generic structs every day: `Vec<T>`, `Option<T>`, `HashMap<K, V>`, `Result<T, E>`.

## Code in `main.rs`
- `Ring<T>` keeps the newest `capacity` items and returns the one that fell off.
- `impl Ring<u32>` adds `average` for numbers only.
- `Labeled<L, V>::map_value` changes the value's type (bytes to megabytes) while keeping the label.

## Exercise
Write `Ring<u32>::average(&self) -> Option<f64>`. Sum into a `u64` so many large values can't overflow.

## Run it
```bash
cd days/day033
rustc --edition 2021 --test main.rs -o /tmp/day033_test && /tmp/day033_test
rustc --edition 2021 main.rs -o /tmp/day033 && /tmp/day033
```
