# Day 001c (bonus): Reading Compiler Errors

**Goal:** read a Rust error message calmly, find the line it points at, and fix it. The compiler is a helper, not a judge.

## Words to know
- **Error:** the compiler refuses to build. You must fix it.
- **Warning:** the program still builds, but something looks wrong or unused. Fix these too; CI in this repo treats warnings as errors (`-D warnings`).
- **Error code:** a short id like `E0382`. Every code has a long explanation: `rustc --explain E0382`.
- **Span:** the part of your code the compiler underlines with `^^^`.

## Theory
A typical message has four parts. Read them top to bottom:

```text
error[E0382]: borrow of moved value: `name`      <- 1. code and one-line summary
 --> src/main.rs:5:20                             <- 2. file:line:column
  |
3 |     let other = name;
  |                 ---- value moved here          <- 3. labels on your code
5 |     println!("{}", name);
  |                    ^^^^ value borrowed here after move
  |
help: consider cloning the value                  <- 4. a suggested fix
  |
3 |     let other = name.clone();
  |                     ++++++++
```

1. **Summary line:** what went wrong, in one sentence.
2. **Location:** open that file at that line and column.
3. **Labels:** `-` marks places that lead to the problem, `^` marks the problem itself. Read all labels; the cause is often on an earlier line.
4. **`help:` and `note:`:** the compiler often shows the exact fix, with `+` for text to add and `-` for text to remove.

**How to work through errors**
- Fix the **first** error first. Later errors are often caused by the first one and vanish with it.
- Run `cargo check` after each fix. It's faster than a full build.
- If a message is unclear, run `rustc --explain E0XXX` and read the short example.
- Don't add `.clone()` or `mut` blindly. Read why the compiler wants it, then decide.

**Errors you'll meet most in the first weeks**

| Code | Plain meaning | Usual fix |
|---|---|---|
| E0308 | mismatched types: you gave a `String` where an `i32` was expected | convert the value, or change the type |
| E0382 | you used a value after it was moved | borrow with `&`, or `.clone()`, or reorder the code |
| E0384 | you assigned twice to a variable that isn't `mut` | add `mut`, or make a new variable |
| E0425 | the name doesn't exist here (typo, or out of scope) | check spelling and where it was declared |
| E0499 | two `&mut` borrows of the same value at once | finish using one before making the other |
| E0502 | a `&mut` borrow while a `&` borrow is still in use | shorten the first borrow |
| E0106 | a reference in a return type needs a lifetime | return an owned value, or add a lifetime (Day 37) |
| E0277 | a type doesn't implement a trait that's needed | implement or derive the trait, or use another type |

## Code in `main.rs`
The file can't contain code that fails to compile, so it works with error **text** instead:
- `parse_header(line)` splits a header such as `error[E0382]: borrow of moved value` into its code and summary.
- `parse_location(line)` reads `--> src/main.rs:5:20` into file, line and column.
- `explain(code)` returns a beginner explanation for the common codes in the table above.
- At the bottom of `main` are broken lines in comments. Uncomment one at a time, compile, read the error, then put the comment back.

## Exercise
Write `parse_location(line: &str) -> Option<(String, u32, u32)>`. `" --> src/main.rs:5:20"` gives `("src/main.rs", 5, 20)`. Anything that isn't a location line gives `None`. Hint: `trim`, `strip_prefix("-->")`, then `rsplitn(3, ':')` so a Windows path such as `C:\app\main.rs` still works.

## Run it
```bash
cd days/day001c
rustc --edition 2021 --test main.rs -o /tmp/day001c_test && /tmp/day001c_test
rustc --edition 2021 main.rs -o /tmp/day001c && /tmp/day001c
rustc --explain E0382 | head -20
```
