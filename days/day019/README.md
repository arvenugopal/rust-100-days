# Day 019: Enums & Variants

**Goal:** model "one of these" with a type, not with strings or flags.

## Theory
- `enum Direction { North, East, South, West }`: a value is exactly one variant.
- Variants can carry data in three shapes:
  - none: `Heartbeat`,
  - tuple style: `Square(f64)`,
  - named fields: `Rectangle { width: f64, height: f64 }`.
- Enums get `impl` blocks and methods like structs.
- **`Option<T>`** is a standard enum, `Some(T)` or `None`. Rust has no null, so "might be missing" is always visible in the type.
- Handling a variant usually means `match` (Day 20), which also pulls the data out.

## Code in `main.rs`
- `Direction::turn_right` maps each direction to the next one.
- `Shape::area` handles circles, rectangles, squares and points.
- `parse_command` turns to-do text (`add ..`, `done 2`, `list`) into a `Command` enum, with `Unknown` for anything else.
- `price_of` returns `Option<u32>`.

## Exercise
Write `parse_command(line: &str) -> Command` for `add <item>`, `done <number>` and `list`. Anything else, including `done two`, becomes `Command::Unknown(line)`. Parsing into an enum early means the rest of the program never handles raw strings.

## Run it
```bash
cd days/day019
rustc --edition 2021 --test main.rs -o /tmp/day019_test && /tmp/day019_test
rustc --edition 2021 main.rs -o /tmp/day019 && /tmp/day019
```
