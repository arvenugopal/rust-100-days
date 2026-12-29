# Day 017: Methods & impl Blocks

**Goal:** attach behaviour to a struct.

## Theory
- Methods go in `impl Link { ... }`. The first parameter says how the method uses the value:
  - `&self`: reads it (most methods),
  - `&mut self`: changes it,
  - `self`: takes ownership and consumes it (common for `into_*` conversions).
- Call with a dot: `link.utilisation()`. Rust adds the `&` or `&mut` for you.
- Inside a method, fields are `self.name`, `self.used_mbps`.
- After calling a `self` method, the value has moved, and using it again is a compile error.
- One type can have several `impl` blocks.

## Code in `main.rs`
- `Link::utilisation` and `Link::headroom` read the link.
- `Link::add_flow` changes it.
- `Link::into_report` consumes it and returns a report line.

## Exercise
Write `can_fit(&self, mbps: u64, max_percent: f64) -> bool`: would adding a flow keep the link at or under `max_percent`? A 1000 Mbps link at 700 can take 100 more under 80%, but not 101. Make sure a zero-capacity link returns `false`.

## Run it
```bash
cd days/day017
rustc --edition 2021 --test main.rs -o /tmp/day017_test && /tmp/day017_test
rustc --edition 2021 main.rs -o /tmp/day017 && /tmp/day017
```
