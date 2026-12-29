# Day 040: Iterators & next()

**Goal:** build your own iterator and use the standard adapters on it.

## Theory
- An iterator implements one method: `fn next(&mut self) -> Option<Self::Item>`. `None` means finished.
- `for x in thing` calls `next()` until `None`.
- Implement `Iterator` and you get every adapter for free: `map`, `filter`, `take`, `skip`, `enumerate`, `zip`, `sum`, `count`, `collect`, and more.
- Iterators are **lazy**: building a chain does nothing until something consumes it.
- `type Item = [u8; 4];` declares what the iterator yields (an **associated type**).
- Watch the edges: here, `Fibonacci` stops at the last value that fits in a `u64` instead of overflowing.

## Code in `main.rs`
- `Fibonacci` yields 0, 1, 1, 2, 3 ... and ends cleanly using `checked_add` and `?` on an `Option` field.
- `main` takes the first ten, sums the even terms under four million with `take_while` and `filter`, and counts how many terms fit.
- `Countdown` is a second, simpler iterator.

## Exercise
Write `Countdown::from(n)` as an iterator that yields `n, n-1, .. 1` and then stops. Check that `Countdown::from(4).sum::<u32>()` is 10.

## Run it
```bash
cd days/day040
rustc --edition 2021 --test main.rs -o /tmp/day040_test && /tmp/day040_test
rustc --edition 2021 main.rs -o /tmp/day040 && /tmp/day040
```
