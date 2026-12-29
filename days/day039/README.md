# Day 039: Closures & Fn Traits

**Goal:** pass behaviour around as values.

## Theory
- A closure is an anonymous function: `|x| x > limit`. It can **capture** variables from its surroundings.
- How it uses captured values decides which trait it implements:
  - `Fn`: only reads them; can be called any number of times,
  - `FnMut`: changes them; needs `mut` to call,
  - `FnOnce`: consumes them; can be called once.
- `move |x| ..` takes ownership of captured values. Needed when the closure outlives the current function (returned closures, threads).
- Accept closures with `impl Fn(T) -> bool` or a generic `F: FnMut()`. Return them with `-> impl Fn(..)`.
- Different closures have different types; to store several in one Vec, box them: `Box<dyn Fn(&str) -> String>`.

## Code in `main.rs`
- `filter_by` takes any `Fn`; `over(40)` returns one.
- `apply_each` takes an `FnMut` that adds into `total`.
- `finish` takes an `FnOnce` that moves a String out.
- `pipeline` stores three different boxed closures in one Vec.

## Exercise
Write `limiter(max) -> impl FnMut() -> bool`: a closure that returns `true` for the first `max` calls and `false` after. Each limiter keeps its own count.

## Run it
```bash
cd days/day039
rustc --edition 2021 --test main.rs -o /tmp/day039_test && /tmp/day039_test
rustc --edition 2021 main.rs -o /tmp/day039 && /tmp/day039
```
