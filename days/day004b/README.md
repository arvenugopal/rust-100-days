# Day 004b (bonus): Numbers and Their Limits

**Goal:** know how big each number type can get, what happens at the edge, and how to convert between types without losing data by accident. Day 4 introduced `checked_`, `wrapping_` and `saturating_`; this lesson goes one level deeper.

## Words to know
- **Bit:** a 0 or 1. An 8-bit number has 2⁸ = 256 possible values.
- **Signed / unsigned:** signed types (`i8`, `i32`, ...) hold negative numbers, unsigned types (`u8`, `u32`, ...) don't, so they reach twice as high.
- **Overflow:** the true answer doesn't fit in the type.
- **Truncation:** bits or digits are cut off when converting, so the value changes.
- **Floating point:** `f32`/`f64`, numbers with a fractional part, stored approximately.

## Theory
**Integer ranges.** Every integer type has `MIN` and `MAX` constants:

| Type | MIN | MAX |
|---|---|---|
| `u8` | 0 | 255 |
| `i8` | -128 | 127 |
| `u32` | 0 | 4,294,967,295 |
| `i32` | -2,147,483,648 | 2,147,483,647 |
| `u64` | 0 | about 1.8 × 10¹⁹ |

A signed type has one more negative value than positive, so `i8::MIN.abs()` overflows.

**Overflow in debug and release.** In a debug build, `u8::MAX + 1` panics with "attempt to add with overflow". In a release build it silently wraps to 0, unless `overflow-checks = true` is set in `Cargo.toml`. Don't rely on either: say what you want with `checked_`, `wrapping_`, `saturating_` or `overflowing_` (which returns the wrapped value and a `bool`).

**Division.** Integer division rounds towards zero (`-7 / 2 == -3`). `%` keeps the sign of the left side (`-7 % 2 == -1`); `rem_euclid` always gives a non-negative remainder. Dividing an integer by zero panics; `checked_div` returns `None` instead.

**Converting types.**
- `as` never fails but can change the value: `300_i32 as u8` is `44` (only the low 8 bits are kept), `-1_i32 as u32` is `4294967295`, `3.99_f64 as i32` is `3`, and a float too big for the target saturates.
- `u32::from(x_u8)` only exists when every value fits, so it can't lose data.
- `u8::try_from(x_i32)` returns `Result`: `Ok` when it fits, `Err` when it doesn't. Use this for anything that comes from outside the program.

**Floats.**
- `f64` has about 15 to 16 significant digits, `f32` about 7. `0.1 + 0.2 != 0.3` in both, because 0.1 can't be stored exactly.
- Compare floats with a tolerance: `(a - b).abs() < 1e-9`.
- Float division by zero doesn't panic: `1.0 / 0.0` is `f64::INFINITY`, `0.0 / 0.0` is `NaN` ("not a number"). `NaN` is not equal to anything, not even itself; test it with `is_nan()`.
- Large integers lose precision as floats: `16_777_217_i32 as f32` becomes `16777216.0`. This matters later in the AI track, where models use `f32`.

## Code in `main.rs`
- `add_sensor_readings(a, b)` shows the four overflow styles side by side.
- `to_percent_byte(x)` converts an `i32` to a `u8` safely with `try_from`.
- `close_enough(a, b, tol)` compares floats with a tolerance.
- `average(values)` sums in `u64` so a long list of `u32` values can't overflow.

## Exercise
Write `average(values: &[u32]) -> Option<f64>`: `None` for an empty slice, otherwise the mean. Sum into a `u64` so `[u32::MAX, u32::MAX]` works. Then try summing into a `u32` in a debug build and read the panic.

## Run it
```bash
cd days/day004b
rustc --edition 2021 --test main.rs -o /tmp/day004b_test && /tmp/day004b_test
rustc --edition 2021 main.rs -o /tmp/day004b && /tmp/day004b
```
