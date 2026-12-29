# Day 034: Traits & Implementations

**Goal:** define shared behaviour and implement it for several types.

## Theory
- `trait Shape { fn name(&self) -> String; fn area(&self) -> f64; fn perimeter(&self) -> f64; }` lists what a type must provide.
- `impl Shape for Circle { .. }` provides it for one type.
- Use it two ways:
  - **generics** (`fn print_area<S: Shape>(s: &S)`): the type is fixed at compile time, fastest;
  - **trait objects** (`Box<dyn Shape>`): mix different types in one list, chosen at run time.
- Standard traits work the same way. Implement `fmt::Display` and `{}` printing and `.to_string()` work.
- You can implement your own trait for standard types, and standard traits for your own types, but not a standard trait for a standard type.

## Code in `main.rs`
- `Circle` and `Rectangle` both implement `Shape`.
- `describe_all(&[Box<dyn Shape>])` describes a mixed list; `total_area` adds up any shapes.
- `Rectangle` also implements `Display`.

## Exercise
Add `RightTriangle { a, b }` and implement `Shape` for it: area is `a * b / 2`, perimeter adds the hypotenuse. Add it to the list in `main` without changing `describe_all`.

## Run it
```bash
cd days/day034
rustc --edition 2021 --test main.rs -o /tmp/day034_test && /tmp/day034_test
rustc --edition 2021 main.rs -o /tmp/day034 && /tmp/day034
```
