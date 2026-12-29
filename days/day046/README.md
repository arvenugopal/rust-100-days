# Day 046: Smart Pointers: Box<T>

**Goal:** put values on the heap with `Box<T>`, and use it for recursive types and trait objects.

## Theory
- `Box<T>` owns a value stored on the heap. The box itself is one pointer on the stack. When the box goes out of scope, the value is freed.
- You need a box when the compiler can't know a type's size: a **recursive type** (a list or tree that contains itself) has no fixed size unless the inner part is behind a pointer.
- `Box<dyn Trait>` holds any type that implements the trait. A `Vec<Box<dyn Shape>>` can mix circles and squares.
- `*boxed` gives you the value inside (dereference). Methods work straight through the box: `boxed.area()`.
- Boxing a large value moves only the pointer when you pass it around, not the whole value.
- Most of the time you don't need `Box`. `Vec`, `String` and `HashMap` already keep their data on the heap.

## Code in `main.rs`
- `Expr` is a recursive enum for arithmetic like `(2 + 3) * 4`. `Box<Expr>` lets an expression contain other expressions.
- `eval` walks the tree, and `show` prints it with brackets.
- `Shape` is a trait, and `total_area` takes a `Vec<Box<dyn Shape>>` holding different shapes.

## Exercise
Add a `Neg(Box<Expr>)` variant for negation, so that `-(2 + 3)` evaluates to `-5`. Update `eval` and `show`, and add a test.

## Run it
```bash
cd days/day046
rustc --edition 2021 --test main.rs -o /tmp/day046_test && /tmp/day046_test
rustc --edition 2021 main.rs -o /tmp/day046 && /tmp/day046
```
