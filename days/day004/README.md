# Day 004: Scalar Types

**Goal:** pick the right number type and handle overflow on purpose.

## Theory
- **Integers:** signed `i8` to `i128`, unsigned `u8` to `u128`, plus `isize`/`usize` (pointer-sized, used for indexes and lengths). Default is `i32`.
- **Floats:** `f64` (default) and `f32`. Compare floats with a tolerance, not `==`.
- **`bool`** is `true`/`false`. **`char`** is a Unicode scalar value, 4 bytes, written with single quotes: `'✓'`.
- **Overflow:** in a debug build `255u8 + 1` panics; in release it wraps. Say what you mean instead:
  - `checked_add` returns `Option` (`None` on overflow),
  - `wrapping_add` wraps around,
  - `saturating_add` stops at the max.
- `as` converts between number types and can truncate. `u64::from(x)` only compiles when no data can be lost.

## Code in `main.rs`
- `decrement_ttl` uses `checked_sub` so TTL 0 can't underflow. It returns `Option<u8>`: `None` means drop the packet. (`Option` and `match` get full days on 19 to 21.)
- `mbps_to_bytes_per_sec` works in `u64`, so a 400G link fits.
- `utilisation_percent` converts to `f64` for a readable percentage.

## Exercise
Write `mbps_to_bytes_per_sec(mbps: u64) -> u64`. Check it with 8 Mbps (1,000,000 bytes/s) and 400,000 Mbps. Then try the same with `u32` and see where it overflows.

## Run it
```bash
cd days/day004
rustc --edition 2021 --test main.rs -o /tmp/day004_test && /tmp/day004_test
rustc --edition 2021 main.rs -o /tmp/day004 && /tmp/day004
```
