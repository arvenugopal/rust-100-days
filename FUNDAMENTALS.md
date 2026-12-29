# Rust Fundamentals: Tools, Commands and Core Language

The reference I keep open while working through the 100 days: the toolchain and the commands you type every day, how a project is laid out, and the core language with short examples. Each section points to the day that goes deeper.

---

## 1. Installing the toolchain

| Command | What it does |
|---|---|
| `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` | Install `rustup` on Linux or macOS (on Windows, run `rustup-init.exe` from rustup.rs) |
| `rustup update` | Update Rust to the latest stable release |
| `rustup show` | Show installed toolchains and which one is active |
| `rustup toolchain install nightly` | Install the nightly toolchain alongside stable |
| `rustup component add clippy rustfmt` | Add the linter and the formatter |
| `rustup target add wasm32-unknown-unknown` | Add a compile target (WebAssembly here) |
| `rustup doc --std` | Open the standard library docs offline |
| `rustc --version`, `cargo --version` | Check what's installed |

Three tools, three jobs:
- **`rustup`** manages Rust versions and components.
- **`rustc`** is the compiler. You rarely call it directly; the day folders in this repo do, so each lesson is one file.
- **`cargo`** builds projects, runs tests, and fetches libraries ("crates") from [crates.io](https://crates.io).

---

## 2. Cargo commands you use every day

| Command | What it does |
|---|---|
| `cargo new my_app` | New binary project with `src/main.rs` and a git repo |
| `cargo new --lib my_lib` | New library project with `src/lib.rs` |
| `cargo init` | Turn the current folder into a Cargo project |
| `cargo check` | Type-check without building a binary. The fastest feedback loop |
| `cargo build` | Debug build into `target/debug/` |
| `cargo build --release` | Optimised build into `target/release/` |
| `cargo run` | Build and run. Pass program arguments after `--`: `cargo run -- --port 8080` |
| `cargo run -p day85_ai_agent` | Run one package in a workspace |
| `cargo test` | Run unit, integration and doc tests |
| `cargo test parse` | Run only tests whose name contains `parse` |
| `cargo test -- --nocapture` | Show `println!` output from tests |
| `cargo fmt` | Format all code (`cargo fmt --check` in CI) |
| `cargo clippy` | Lint for bugs and non-idiomatic code (`-- -D warnings` fails on any warning) |
| `cargo doc --open` | Build HTML docs for your crate and its dependencies |
| `cargo add serde_json` | Add a dependency to `Cargo.toml` |
| `cargo add tokio --features full` | Add a dependency with features turned on |
| `cargo add --dev pretty_assertions` | Add a test-only dependency |
| `cargo remove serde_json` | Remove a dependency |
| `cargo update` | Update `Cargo.lock` to the newest versions `Cargo.toml` allows |
| `cargo tree` | Show the dependency tree |
| `cargo install ripgrep` | Install a Rust command-line tool into `~/.cargo/bin` |
| `cargo clean` | Delete `target/` |

Single-file work without Cargo, as in this repo's `days/` folders:

```bash
rustc --edition 2021 main.rs -o /tmp/app && /tmp/app            # build and run
rustc --edition 2021 --test main.rs -o /tmp/app_test && /tmp/app_test   # run the tests
```

---

## 3. Project layout

```text
my_app/
├── Cargo.toml        # manifest: name, version, edition, dependencies
├── Cargo.lock        # exact versions resolved (commit it for binaries)
├── src/
│   ├── main.rs       # entry point of a binary: fn main()
│   ├── lib.rs        # entry point of a library (optional)
│   ├── config.rs     # a module: `mod config;` in main.rs or lib.rs
│   └── bin/
│       └── tool.rs   # extra binary: cargo run --bin tool
├── tests/            # integration tests, each file is its own test crate
├── examples/         # cargo run --example demo
├── benches/          # benchmarks
└── target/           # build output, never committed
```

`Cargo.toml`:

```toml
[package]
name = "my_app"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["full"] }

[dev-dependencies]
# only for tests and examples
```

- Version `"1"` means "any 1.x.y", following semantic versioning. `Cargo.lock` pins the exact one.
- A **workspace** groups several packages under one `Cargo.toml` with `[workspace] members = [...]`, sharing one `target/` and one lock file. This repo's capstones are a workspace.

---

## 4. Hello, printing and comments

```rust
fn main() {
    let name = "Rust";
    let port = 8080;
    println!("Hello, {name}!");              // capture a variable
    println!("{} listens on {}", name, port); // positional
    println!("{:?}", (1, "two"));            // Debug form
    println!("{:#?}", vec![1, 2]);           // pretty Debug
    println!("{:>8}|{:<8}|{:^8}", "r", "l", "c"); // align in 8 columns
    println!("{:.2} {:08.3} {:x} {:b}", 3.14159, 2.5, 255, 5); // decimals, zero pad, hex, binary
    eprintln!("this goes to stderr");
    let s = format!("{name}:{port}");        // build a String instead of printing
    assert_eq!(s, "Rust:8080");
}
```

```rust
// line comment
/* block comment */
/// doc comment for the item below (shows in `cargo doc`)
//! doc comment for the enclosing module or crate
```

---

## 5. Variables, mutability, shadowing and constants (Days 2 and 3)

```rust
let x = 5;              // immutable
let mut count = 0;      // mutable
count += 1;

let input = " 42 ";     // shadowing: new binding, can change type
let input: u32 = input.trim().parse().unwrap();

const MAX_RETRIES: u32 = 3;          // compile-time constant, type required
static APP_NAME: &str = "noc-agent"; // one fixed memory location for the whole program
```

---

## 6. Types (Days 4 and 5)

| Kind | Types | Example |
|---|---|---|
| Signed integers | `i8 i16 i32 i64 i128 isize` | `let t: i32 = -40;` |
| Unsigned integers | `u8 u16 u32 u64 u128 usize` | `let port: u16 = 443;` |
| Floats | `f32 f64` | `let ratio = 0.75;` (f64) |
| Boolean | `bool` | `let up = true;` |
| Character | `char` (4 bytes, Unicode) | `let ok = '✓';` |
| Tuple | `(T, U, ...)` | `let ep: (&str, u16) = ("db", 5432);` |
| Array | `[T; N]` | `let ip: [u8; 4] = [10, 0, 0, 1];` |
| Slice | `&[T]` | `let first_two = &ip[..2];` |
| Owned text | `String` | `let s = String::from("hi");` |
| Borrowed text | `&str` | `let t: &str = "hi";` |
| Unit (nothing) | `()` | what a function with no return type gives back |

Number literals: `1_000_000`, `0xff`, `0o77`, `0b1010`, `5u8`, `2.5f32`.

Conversions:

```rust
let a: u8 = 200;
let b = a as u32;               // `as`: numeric cast, can truncate (300 as u8 == 44)
let c = u64::from(a);           // From: only compiles when nothing can be lost
let d: u8 = u8::try_from(300u32).unwrap_or(u8::MAX); // TryFrom: checked
let n: i32 = "42".parse().unwrap();                 // text to number
let t = n.to_string();                              // number to text
let s: String = "abc".into();                       // &str to String
```

Overflow is a panic in debug builds and wraps in release, so be explicit: `checked_add` (returns `Option`), `wrapping_add`, `saturating_add`.

---

## 7. Operators

| Operators | Meaning |
|---|---|
| `+ - * / %` | Arithmetic (integer `/` truncates) |
| `+= -= *= /= %=` | Compound assignment (needs `mut`) |
| `== != < > <= >=` | Comparison |
| `&& \|\| !` | Logical |
| `& \| ^ << >>` | Bitwise |
| `..` `..=` | Ranges: `0..5` is 0 to 4, `0..=5` is 0 to 5 |
| `?` | Return early on `Err` or `None` |
| `&` `&mut` `*` | Borrow, borrow mutably, dereference |

Rust has no `++` or `--`, and no ternary `a ? b : c`; use `if a { b } else { c }`.

---

## 8. Functions and expressions (Day 6)

```rust
fn usable_hosts(prefix: u8) -> u64 {
    if prefix > 32 {
        return 0;                // early return
    }
    (1u64 << (32 - prefix)) - 2  // last expression, no semicolon, is the return value
}

fn min_max(v: &[i32]) -> (i32, i32) {   // several values come back as a tuple
    (*v.iter().min().unwrap(), *v.iter().max().unwrap())
}
```

Blocks are expressions too: `let y = { let x = 3; x * 2 };` sets `y` to 6.

---

## 9. Control flow (Days 7, 8 and 20)

```rust
let rtt = 42;
let label = if rtt < 20 { "good" } else if rtt < 100 { "fair" } else { "poor" };

let mut attempt = 0;
let result = loop {              // loop can return a value with break
    attempt += 1;
    if attempt == 3 { break attempt * 10; }
};

while attempt > 0 { attempt -= 1; }

for i in 0..3 { println!("{i}"); }               // 0, 1, 2
for (i, host) in ["a", "b"].iter().enumerate() { println!("{i} {host}"); }

'outer: for x in 0..10 {
    for y in 0..10 {
        if x * y > 20 { break 'outer; }          // leave both loops
    }
}

let class = match 443 {
    22 | 23 => "shell",
    80 | 443 => "web",
    1..=1023 => "well-known",
    _ => "other",
};
```

---

## 10. Ownership and borrowing (Days 9 to 14)

The three rules: every value has one owner; there is one owner at a time; the value is dropped when its owner goes out of scope.

```rust
let a = String::from("payload");
let b = a;                     // move: `a` can't be used any more
let c = b.clone();             // deep copy: two owners, two Strings

let n = 5;
let m = n;                     // Copy types (numbers, bool, char) are copied, both stay valid

fn len(s: &str) -> usize { s.len() }    // borrow: read only
fn shout(s: &mut String) { s.push('!'); } // mutable borrow: may change it

let mut msg = String::from("up");
let l = len(&msg);
shout(&mut msg);
```

Borrowing rule: **either** one `&mut` **or** any number of `&` at the same time, never both. References can't outlive what they point to; the compiler tracks this with **lifetimes** (Days 37 and 38).

---

## 11. Lifetimes basics (Days 37 and 38)

A lifetime is the span during which a reference is valid. The compiler infers most of them. You write one when a function returns a reference and the compiler can't tell which input it borrows from.

```rust
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {   // result lives as long as both inputs
    if a.len() >= b.len() { a } else { b }
}

struct Parser<'a> {          // a struct holding a reference needs a lifetime
    input: &'a str,
}

let s: &'static str = "lives for the whole program";  // string literals are 'static
```

If lifetimes get in the way, returning an owned `String` or `Vec` is often the simpler design.

---

## 12. Strings (Days 13 and 29)

```rust
let mut s = String::from("show");   // owned, growable, UTF-8
s.push(' ');
s.push_str("ip route");
let first = &s[0..4];               // &str slice by byte range ("show")
let words: Vec<&str> = s.split_whitespace().collect();
let has = s.contains("route");
let upper = s.to_uppercase();
let trimmed = "  x  ".trim();
let (k, v) = "mtu=9000".split_once('=').unwrap();
for ch in "வணக்கம்".chars() { print!("{ch} "); } // iterate characters, not bytes
```

`s.len()` counts bytes, `s.chars().count()` counts characters. Take `&str` in function parameters; return `String` when you build new text.

---

## 13. Structs and methods (Days 15 to 18)

```rust
#[derive(Debug, Clone, PartialEq)]
struct Link {
    name: String,
    capacity_mbps: u64,
    used_mbps: u64,
}

impl Link {
    fn new(name: &str, capacity_mbps: u64) -> Self {   // associated function (constructor)
        Self { name: name.to_string(), capacity_mbps, used_mbps: 0 }
    }
    fn utilisation(&self) -> f64 {                     // &self: read
        self.used_mbps as f64 / self.capacity_mbps as f64 * 100.0
    }
    fn add_flow(&mut self, mbps: u64) {                // &mut self: change
        self.used_mbps += mbps;
    }
}

struct Port(u16);   // tuple struct (newtype)
struct DryRun;      // unit struct (marker)

let mut l = Link::new("uplink", 10_000);
l.add_flow(2_500);
println!("{:.1}% {l:?}", l.utilisation());
```

---

## 14. Enums, Option and match (Days 19 to 22)

```rust
enum Event {
    LinkUp { iface: String },
    Latency(u32),
    Heartbeat,
}

fn describe(e: &Event) -> String {
    match e {
        Event::LinkUp { iface } => format!("{iface} up"),
        Event::Latency(ms) if *ms > 100 => format!("slow: {ms} ms"),  // guard
        Event::Latency(ms) => format!("{ms} ms"),
        Event::Heartbeat => "alive".into(),
    }
}

let port: Option<u16> = Some(443);      // Option: a value or nothing; Rust has no null
if let Some(p) = port { println!("port {p}"); }
let p = port.unwrap_or(80);
let doubled = port.map(|p| p * 2);
let Some(p) = port else { return; };    // let-else: bind or leave early
```

---

## 15. Error handling with Result and ? (Days 25 to 27)

```rust
use std::num::ParseIntError;

fn parse_port(s: &str) -> Result<u16, ParseIntError> {
    let n: u16 = s.trim().parse()?;   // ? returns the Err to the caller
    Ok(n)
}

#[derive(Debug)]
enum ConfigError {
    Missing(String),
    BadPort(String),
}

fn port_from(line: &str) -> Result<u16, ConfigError> {
    let (_, v) = line.split_once('=').ok_or(ConfigError::Missing("=".into()))?;
    v.trim().parse().map_err(|_| ConfigError::BadPort(v.into()))
}

match parse_port("8080") {
    Ok(p) => println!("port {p}"),
    Err(e) => eprintln!("bad port: {e}"),
}
```

- `unwrap()` and `expect("msg")` panic on `Err`/`None`. Fine in tests and quick tools, not in services.
- `panic!("...")` is for bugs, not for expected failures like bad input or a closed socket.
- In applications, the `anyhow` crate gives one error type for everything; in libraries, `thiserror` derives clean custom errors.
- `fn main() -> Result<(), Box<dyn std::error::Error>>` lets you use `?` in `main`.

---

## 16. Collections (Days 28 to 31)

```rust
use std::collections::{HashMap, HashSet};

let mut v: Vec<u32> = Vec::new();
v.push(10);
let w = vec![3, 1, 2];
let first = w.first();              // Option<&u32>
let third = w.get(2);               // Option<&u32>, no panic
let mut sorted = w.clone();
sorted.sort();

let mut hits: HashMap<String, u32> = HashMap::new();
*hits.entry("web-01".into()).or_insert(0) += 1;   // count
if let Some(n) = hits.get("web-01") { println!("{n}"); }

let mut seen = HashSet::new();
let is_new = seen.insert("10.0.0.1");             // false if already there
```

Also in `std::collections`: `BTreeMap` (sorted keys), `VecDeque` (queue), `BinaryHeap` (priority queue).

---

## 17. Iterators and closures (Days 39 to 42)

```rust
let latencies = vec![12, 48, 7, 130, 22];
let slow: Vec<u32> = latencies.iter().copied().filter(|&ms| ms > 40).collect();
let total: u32 = latencies.iter().sum();
let max = latencies.iter().max();
let labels: Vec<String> = latencies.iter().map(|ms| format!("{ms}ms")).collect();
let any_bad = latencies.iter().any(|&ms| ms > 100);
let first_bad = latencies.iter().position(|&ms| ms > 100);

let threshold = 40;
let is_slow = |ms: u32| ms > threshold;   // closure: captures `threshold`
```

`iter()` borrows items, `iter_mut()` borrows them mutably, `into_iter()` takes ownership. Iterators are lazy: nothing runs until `collect`, `sum`, `for` or similar pulls the values.

---

## 18. Traits and generics (Days 32 to 36)

```rust
trait Tool {
    fn name(&self) -> &str;
    fn run(&self, input: &str) -> String;
    fn describe(&self) -> String {               // default method
        format!("tool {}", self.name())
    }
}

struct Echo;
impl Tool for Echo {
    fn name(&self) -> &str { "echo" }
    fn run(&self, input: &str) -> String { input.to_string() }
}

fn run_all(tools: &[Box<dyn Tool>], input: &str) -> Vec<String> {  // dynamic dispatch
    tools.iter().map(|t| t.run(input)).collect()
}

fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {               // generic with bounds
    let mut max = items[0];
    for &i in items { if i > max { max = i; } }
    max
}
```

Common derivable traits: `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord`, `Default`. Others you implement often: `Display` (for `{}`), `From` (conversions), `Iterator`.

---

## 19. Modules and crates (Days 23 and 24)

```rust
mod net {
    pub struct Endpoint { pub host: String, pub port: u16 }

    pub fn parse(s: &str) -> Option<Endpoint> {
        let (h, p) = s.rsplit_once(':')?;
        Some(Endpoint { host: h.into(), port: p.parse().ok()? })
    }

    fn helper() {}   // private: only visible inside `net`
}

use net::{parse, Endpoint};
```

- Everything is private by default; `pub` makes it visible to the parent module.
- `mod config;` in `main.rs` loads `src/config.rs` (or `src/config/mod.rs`).
- Paths: `crate::net::parse` (from the crate root), `super::x` (parent module), `self::x` (this module).
- External crates come from `Cargo.toml` and are used by name: `use serde_json::json;`.

---

## 20. Tests (Days 43 to 45)

```rust
pub fn add(a: i32, b: i32) -> i32 { a + b }

#[cfg(test)]              // compiled only for `cargo test`
mod tests {
    use super::*;

    #[test]
    fn adds() {
        assert_eq!(add(2, 3), 5);
        assert!(add(1, 1) > 0, "custom message {}", 42);
    }

    #[test]
    #[should_panic(expected = "divide by zero")]
    fn panics() {
        panic!("divide by zero");
    }
}
```

- Integration tests live in `tests/*.rs` and use your crate like an outside user would.
- Code in `///` doc comments inside ```` ``` ```` blocks runs as a doc test.

---

## 21. Macros you use every day

Macros end in `!` and expand into code at compile time.

| Macro | What it does | Example |
|---|---|---|
| `println!` / `print!` | Print to stdout (with / without newline) | `println!("{x}")` |
| `eprintln!` | Print to stderr | `eprintln!("error: {e}")` |
| `format!` | Build a `String` | `let s = format!("{h}:{p}");` |
| `write!` / `writeln!` | Write formatted text into a writer or `String` | `writeln!(out, "{line}")?;` |
| `vec!` | Create a `Vec` | `let v = vec![1, 2, 3];` |
| `assert!` / `assert_eq!` / `assert_ne!` | Check in tests (and in code) | `assert_eq!(a, b);` |
| `debug_assert!` | Check only in debug builds | `debug_assert!(n < 10);` |
| `panic!` | Stop the thread with a message | `panic!("bad state")` |
| `todo!` / `unimplemented!` | Placeholder that compiles and panics if reached | `fn f() -> u32 { todo!() }` |
| `unreachable!` | Mark code that should never run | `_ => unreachable!()` |
| `dbg!` | Print an expression with file and line, return its value | `let y = dbg!(x * 2);` |
| `matches!` | `true` if a value fits a pattern | `matches!(state, State::Up \| State::Ready)` |
| `include_str!` | Embed a file's text at compile time | `const SQL: &str = include_str!("q.sql");` |
| `env!` | Read a build-time environment variable | `env!("CARGO_PKG_VERSION")` |
| `macro_rules!` | Write your own macro | `macro_rules! sq { ($x:expr) => { $x * $x }; }` |

---

## 22. Attributes

Attributes start with `#[...]` (for the next item) or `#![...]` (for the whole file or crate).

| Attribute | What it does |
|---|---|
| `#[derive(Debug, Clone, PartialEq)]` | Generate trait implementations |
| `#[test]` | Mark a test function |
| `#[cfg(test)]` | Compile only when testing |
| `#[cfg(target_os = "linux")]` | Compile only on one platform |
| `#[allow(dead_code)]` / `#[deny(warnings)]` | Turn a lint off or make it an error |
| `#[must_use]` | Warn if the caller ignores the return value |
| `#[inline]` | Hint to inline a small function |
| `#[should_panic]` | The test passes only if it panics |
| `#[tokio::main]` | Start the tokio async runtime in `main` |
| `#[derive(Serialize, Deserialize)]` | serde: convert to and from JSON and other formats |
| `#![forbid(unsafe_code)]` | Crate-wide: refuse any `unsafe` block |

---

## 23. Smart pointers and concurrency (Days 46 to 52)

| Type | Use it when |
|---|---|
| `Box<T>` | A value must live on the heap (recursive types, `Box<dyn Trait>`) |
| `Rc<T>` | Several owners on one thread |
| `RefCell<T>` | Change data behind a shared reference, checked at runtime |
| `Arc<T>` | Several owners across threads |
| `Mutex<T>` / `RwLock<T>` | Shared mutable data across threads |

```rust
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

let boxed: Box<dyn Fn(u32) -> u32> = Box::new(|x| x + 1);   // Box: heap value, trait object
let shared = Rc::new(String::from("config"));               // Rc: shared ownership
let again = Rc::clone(&shared);                             // count is now 2
let log = RefCell::new(Vec::new());                         // RefCell: mutate through &
log.borrow_mut().push("event");

let counter = Arc::new(Mutex::new(0));                      // Arc + Mutex: share across threads
let handles: Vec<_> = (0..4).map(|_| {
    let c = Arc::clone(&counter);
    thread::spawn(move || { *c.lock().unwrap() += 1; })
}).collect();
for h in handles { h.join().unwrap(); }

let (tx, rx) = mpsc::channel();
thread::spawn(move || tx.send("done").unwrap());
println!("{}", rx.recv().unwrap());
```

---

## 24. Async and await (Days 61 to 64)

```rust
// Cargo.toml: tokio = { version = "1", features = ["full"] }
use std::time::Duration;

async fn fetch(id: u32) -> String {
    tokio::time::sleep(Duration::from_millis(50)).await;   // waits without blocking a thread
    format!("result {id}")
}

#[tokio::main]
async fn main() {
    let (a, b) = tokio::join!(fetch(1), fetch(2));          // run both at the same time
    println!("{a}, {b}");
}
```

`async fn` returns a future that does nothing until it's awaited. A runtime such as **tokio** drives futures: `#[tokio::main] async fn main()`, `tokio::spawn`, `tokio::time::timeout`, `tokio::sync::mpsc`. Use async for many concurrent network calls (LLM APIs, HTTP services); use threads for CPU-heavy work.

---

## 25. Coming from Python

| Python | Rust |
|---|---|
| `pip install requests` | `cargo add reqwest` |
| `python app.py` | `cargo run` |
| `pytest` | `cargo test` |
| `black .` / `ruff` | `cargo fmt` / `cargo clippy` |
| `requirements.txt` / `pyproject.toml` | `Cargo.toml` (+ `Cargo.lock`) |
| `venv` | Not needed: dependencies are per project |
| `x = 5` (rebindable) | `let mut x = 5;` |
| `None` | `Option<T>`: `Some(v)` / `None` |
| `try` / `except` | `Result<T, E>`, `?`, `match` |
| `list` / `dict` / `set` | `Vec<T>` / `HashMap<K, V>` / `HashSet<T>` |
| `class` | `struct` + `impl` |
| abstract base class / protocol | `trait` |
| `for i, x in enumerate(xs)` | `for (i, x) in xs.iter().enumerate()` |
| `[x * 2 for x in xs if x > 0]` | `xs.iter().filter(\|&&x\| x > 0).map(\|x\| x * 2).collect::<Vec<_>>()` |
| `f"{name}:{port}"` | `format!("{name}:{port}")` |
| `with open(p) as f:` | `std::fs::read_to_string(p)?` (files close when dropped) |
| `json.loads(s)` | `serde_json::from_str(s)?` |
| `asyncio` | `tokio` |
| garbage collector | ownership: freed when the owner goes out of scope |

---

## 26. Compiler errors you'll meet first

| Code | Message | Usual fix |
|---|---|---|
| E0384 | cannot assign twice to immutable variable | Add `mut` |
| E0382 | borrow of moved value | Borrow with `&` instead of moving, or `.clone()` on purpose |
| E0499 | cannot borrow as mutable more than once | Finish with the first `&mut` before taking another |
| E0502 | cannot borrow as mutable because it is also borrowed as immutable | Stop using the `&` before the `&mut`, or copy the value out first |
| E0308 | mismatched types | Check the function signature; convert with `as`, `into()` or `parse()` |
| E0425 | cannot find value in this scope | Typo, or it was declared in an inner block |
| E0433 | failed to resolve: use of undeclared type | Add the `use` line or the dependency |
| E0106 | missing lifetime specifier | Return an owned value, or tie the output to an input with `'a` (Day 37) |

`rustc --explain E0382` prints the long explanation with examples.
