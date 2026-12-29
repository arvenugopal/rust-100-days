# Day 014: Array & Vec Slices

**Goal:** write one function that works on arrays, Vecs and parts of either.

## Theory
- `&[T]` is a slice: a borrowed view of a run of elements. `&arr`, `&vec` and `&vec[1..4]` all become `&[u32]`.
- Ranges: `[a..b]` from a up to b (not included), `[a..]` to the end, `[..b]` from the start, `[..]` everything. Out-of-range slicing panics.
- Useful slice methods: `len`, `is_empty`, `first`, `last`, `contains`, `split_at`, `chunks(n)`, `windows(n)`.
- `windows(3)` yields every overlapping run of 3 elements, which is exactly a moving average window.
- `&mut [T]` gives a mutable view, for in-place changes like `sort()`.

## Code in `main.rs`
- `total(&[u32])` sums an array, a Vec or a sub-slice.
- `last_n(samples, n)` returns the tail as a slice, with no copying.
- `moving_average(samples, 3)` smooths daily temperatures using `windows`. The `.map(..).collect()` chain is a preview of iterators (Days 40 to 42).

## Exercise
Write `moving_average(samples: &[u32], size: usize) -> Vec<f64>`. `[2, 4, 6, 8]` with size 2 gives `[3.0, 5.0, 7.0]`. Return an empty Vec for size 0 or too few samples.

## Run it
```bash
cd days/day014
rustc --edition 2021 --test main.rs -o /tmp/day014_test && /tmp/day014_test
rustc --edition 2021 main.rs -o /tmp/day014 && /tmp/day014
```
