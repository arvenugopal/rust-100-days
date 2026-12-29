# Day 028: Vectors (Vec<T>)

**Goal:** use the list type you'll reach for most.

## Theory
- `Vec<T>` is a growable list on the heap: `Vec::new()`, `vec![1, 2, 3]`, `Vec::with_capacity(n)`.
- Add and remove: `push`, `pop`, `insert`, `remove`, `extend`, `drain(range)`, `retain(|x| ..)`, `clear`.
- Read: `v[i]` panics when out of range; `v.get(i)` returns `Option`. Also `first`, `last`, `len`, `is_empty`, `contains`.
- Sort: `sort()`, `sort_unstable()` (faster, no order guarantee for equal items), `sort_by(|a, b| ..)`, `sort_by_key`. Then `dedup()` removes neighbours that are equal.
- Pass `&[T]` to functions that only read; `&mut Vec<T>` when they need to grow or shrink the list.
- `.to_vec()` copies a slice into a new Vec.

## Code in `main.rs`
- `push_bounded` keeps only the newest `max` samples using `drain`.
- `slowest` sorts by RTT descending, breaking ties by host name with `.then(..)`.
- `main` walks through the common Vec methods.

## Exercise
Write `median_rtt(&[Sample]) -> Option<u32>`: `None` when empty, else the middle value after sorting (the lower middle for an even count).

## Run it
```bash
cd days/day028
rustc --edition 2021 --test main.rs -o /tmp/day028_test && /tmp/day028_test
rustc --edition 2021 main.rs -o /tmp/day028 && /tmp/day028
```
