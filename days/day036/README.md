# Day 036: Trait Bounds & where

**Goal:** say exactly what a generic type must support.

## Theory
- Bounds combine with `+`: `T: Display + PartialOrd`.
- Long bound lists read better in a `where` clause:
  ```rust
  fn tally<T>(items: &[T]) -> HashMap<T, usize>
  where
      T: Eq + Hash + Clone,
  ```
- `impl Trait` in argument position is shorthand: `fn join_debug(items: impl IntoIterator<Item = impl Debug>)`.
- `impl Trait` in return position hides the exact type: `fn over(limit: u32) -> impl Fn(u32) -> bool`.
- Bounds also work on impl blocks: `impl<T: Display> Report for T { .. }`.
- The compiler error for a missing bound names the trait to add, so read it.

## Code in `main.rs`
- `report_over` needs `Display` to print and `PartialOrd` to compare.
- `tally` uses a `where` clause for a HashMap key.
- `join_debug` takes any iterable of debug-printable items.

## Exercise
Write `peak<M>(metrics: &[M]) -> Option<f64> where M: Metric`. It should work for `Temperature` and `Humidity` lists, and return `None` for an empty list.

Hint: `.map(Metric::value).reduce(f64::max)`.

## Run it
```bash
cd days/day036
rustc --edition 2021 --test main.rs -o /tmp/day036_test && /tmp/day036_test
rustc --edition 2021 main.rs -o /tmp/day036 && /tmp/day036
```
