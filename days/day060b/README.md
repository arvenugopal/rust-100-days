# Day 060b (bonus): Macros with macro_rules!

**Goal:** understand what a macro is, read the macros you already use (`println!`, `vec!`, `assert_eq!`), and write small ones of your own.

## Words to know
- **Macro:** code that writes code. It runs at compile time and expands into ordinary Rust before type checking.
- **`!`:** marks a macro call: `println!(...)`, `vec![...]`.
- **Pattern / matcher:** the shape of input a macro rule accepts.
- **Fragment specifier:** the kind of code a piece of the pattern matches, such as `$x:expr` (an expression) or `$name:ident` (a name).
- **Repetition:** `$( ... ),*` means "this part, any number of times, separated by commas".

## Theory
**Why macros exist.** A function has a fixed number of arguments of fixed types. `println!` takes any number of values of any type and checks the format string at compile time; `vec![1, 2, 3]` takes any number of items. Functions can't do that, so these are macros.

**Declarative macros** (`macro_rules!`) work like `match`, but on code instead of values:

```rust
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}
let n = square!(4); // expands to 4 * 4
```

Each rule is `(pattern) => { expansion };`. The first rule that matches is used.

**Common fragment specifiers**

| Specifier | Matches | Example input |
|---|---|---|
| `expr` | an expression | `2 + 3`, `x.len()` |
| `ident` | a name | `total`, `Point` |
| `ty` | a type | `u32`, `Vec<String>` |
| `literal` | a literal value | `42`, `"hi"` |
| `tt` | any single token tree | almost anything |

**Repetition.** `$( $item:expr ),*` matches zero or more comma-separated expressions. In the expansion, `$( ... )*` repeats once per item. Add `$(,)?` to allow a trailing comma.

**Things to know**
- Macros expand before types are checked, so errors can point inside the expansion. Keep macros small.
- Arguments are pasted as code. In `square!(a + 1)`, the `expr` fragment keeps `a + 1` grouped, so it becomes `(a + 1) * (a + 1)`. This is safer than C's text macros.
- Variables created inside a macro don't clash with yours ("hygiene").
- A macro must be defined above the code that uses it in the file. `#[macro_export]` makes it usable from other crates.
- A macro that accepts zero items can trigger warnings in that case only (for example an unused `mut`). `string_map!` silences it with `#[allow(unused_mut)]` on that one line.
- Prefer a function when a function can do the job. Reach for a macro for variable numbers of arguments, repeating boilerplate (for example one `impl` per type), or building small "mini languages".
- **Procedural macros** (`#[derive(Debug)]`, attribute macros) are a second kind, written as separate crates that transform code with Rust. This lesson sticks to `macro_rules!`.

**See the expansion.** With Cargo, `cargo install cargo-expand` then `cargo expand` shows the code your macros produce.

## Code in `main.rs`
- `square!` is the simplest macro: one rule, one expression.
- `max_of!` uses recursion: one value is the answer; for more, compare the first with `max_of!` of the rest.
- `string_map!` builds a `HashMap<String, String>` from `key => value` pairs.
- `make_unit!` writes a newtype struct and its `Display` impl for each name you give it, removing repeated boilerplate.
- `check!` is a tiny assertion macro that reports the expression's source text using `stringify!`.

## Exercise
Write `max_of!` so `max_of!(3)` is `3`, `max_of!(3, 9, 4)` is `9`, and a trailing comma is allowed. Hint: two rules, one for a single expression and one for `$first:expr, $($rest:expr),+`.

## Run it
```bash
cd days/day060b
rustc --edition 2021 --test main.rs -o /tmp/day060b_test && /tmp/day060b_test
rustc --edition 2021 main.rs -o /tmp/day060b && /tmp/day060b
```
