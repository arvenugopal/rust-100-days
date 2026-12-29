# Day 032: Generics in Functions

**Goal:** write one function that works for many types.

## Theory
- `fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T>` works for integers, floats, chars, anything comparable and copyable.
- The part after `T:` is a **trait bound**: what `T` must be able to do. Without `PartialOrd` you can't use `>`.
- Several parameters: `fn zip_pairs<K: Clone, V: Clone>(..)`.
- **Turbofish** names the type when it can't be inferred: `largest::<u8>(&[])`, `"5".parse::<u32>()`.
- `impl Fn(&T) -> bool` in a parameter accepts any closure with that shape.
- Generics are compiled into a separate copy per type used, so they're as fast as hand-written versions.

## Code in `main.rs`
- `largest` returns the biggest item of any comparable type, or `None` for an empty slice.
- `clamp` keeps any ordered value inside a range.
- `zip_pairs` pairs keys with values of two different types.

## Exercise
Write `count_where<T>(items: &[T], test: impl Fn(&T) -> bool) -> usize`. Use it on RTTs (`|&ms| ms > 40`) and on interface names (`|s| s.starts_with("eth")`).

## Run it
```bash
cd days/day032
rustc --edition 2021 --test main.rs -o /tmp/day032_test && /tmp/day032_test
rustc --edition 2021 main.rs -o /tmp/day032 && /tmp/day032
```
