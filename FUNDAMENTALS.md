# Rust Fundamentals — Complete Theory & Examples

A beginner-friendly reference covering every core Rust concept you need before building AI Agents, MCP Servers, and RAG systems.

---

## 1. Variables, Mutability & Shadowing (Days 1–3)

In Rust, variables are **immutable by default**. Use `mut` when a value needs to change.

```rust
let x = 5;          // immutable
let mut y = 10;     // mutable
y = 20;

// Shadowing: re-declaring with `let` can even change the type
let spaces = "   ";
let spaces = spaces.len(); // now usize
```

---

## 2. Data Types: Scalars, Tuples & Arrays (Days 4–5)

- **Integers:** `i32` (signed), `u64` (unsigned)
- **Floats:** `f64`
- **Booleans & Chars:** `bool`, `char`
- **Tuple:** fixed-length, mixed types: `let pair: (i32, &str) = (1, "ok");`
- **Array:** fixed-length, same type: `let nums = [1, 2, 3];`

---

## 3. Functions & Control Flow (`if/else`, `loop`, `while`, `for`) (Days 6–8)

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b // no semicolon = return value
}

// Loops
for i in 0..5 {
    println!("{i}");
}

let mut count = 0;
while count < 3 {
    count += 1;
}
```

---

## 4. Ownership & Borrowing (Days 9–14)

- **Ownership:** Each value has one owner; assigning or passing a `String` *moves* ownership.
- **Borrowing (`&T`):** Read-only reference without taking ownership.
- **Mutable Borrowing (`&mut T`):** Only **one** mutable reference at a time (prevents data races).

```rust
fn print_len(s: &String) {
    println!("{}", s.len()); // borrows s
}
```

---

## 5. Structs, Enums & Pattern Matching (Days 15–20)

```rust
struct Agent {
    name: String,
    max_steps: u32,
}

enum Status {
    Running,
    Done(String),
    Failed(String),
}

match status {
    Status::Running => println!("working..."),
    Status::Done(ans) => println!("done: {ans}"),
    Status::Failed(err) => println!("error: {err}"),
}
```

---

## 6. `Option<T>`, `Result<T, E>` & `?` (Days 21–27)

- `Option<T>` handles missing values (`Some(v)` or `None`).
- `Result<T, E>` handles errors (`Ok(v)` or `Err(e)`), and `?` propagates errors cleanly.

---

## 7. Collections, Traits & Tests (Days 28–45)

- **`Vec<T>`** (growable list) & **`HashMap<K, V>`** (key-value map)
- **`trait`** defines shared behavior (like interfaces)
- **`#[test]`** writes unit tests runnable with `cargo test` or `rustc --test main.rs`
