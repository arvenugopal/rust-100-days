# Day 001b (bonus): From Source File to Running Program

**Goal:** understand what happens between typing `main.rs` and seeing output, so build commands stop feeling like magic.

## Words to know
- **Source code:** the text you write in a `.rs` file. The computer can't run it directly.
- **Compiler:** a program (`rustc`) that reads your source code, checks it, and turns it into machine code.
- **Binary (executable):** the file the compiler produces. You run it like any other program.
- **Debug build / release build:** two ways to compile. Debug builds fast and keeps extra checks; release takes longer but runs much faster.

## Theory
1. **You write text.** `main.rs` is just a text file. Any editor works.
2. **The compiler checks it.** `rustc` parses the text, checks types, checks ownership and borrowing (Days 9 to 12), and stops with an error message if anything is wrong. Nothing runs until the code compiles. That's why Rust finds many bugs before the program ever starts.
3. **The compiler writes a binary.** When the checks pass, `rustc` turns the program into machine code for your CPU and writes one file, for example `hello` on Linux and macOS or `hello.exe` on Windows.
4. **You run the binary.** `./hello` starts at `fn main()`. The binary doesn't need Rust installed on the machine it runs on.

```bash
rustc main.rs                 # debug-style build, writes ./main
./main
rustc -O main.rs -o fast      # -O turns on optimisation, like a release build
./fast
```

With Cargo (what you use for real projects) the same steps are:

```bash
cargo new counter && cd counter
cargo build            # debug build into target/debug/counter
cargo run              # build if needed, then run
cargo build --release  # optimised build into target/release/counter
cargo check            # only check for errors, don't write a binary (fastest)
```

- **Debug vs release:** in a debug build, integer overflow panics and the code isn't optimised. In a release build, overflow wraps (unless you turn the check on) and the code is much faster. Always time programs in release (the Rust for AI track's speed lesson shows why).
- **`cfg!(debug_assertions)`** is `true` in a debug build and `false` in an optimised one, so a program can tell which kind it is.
- **Exit code:** when `main` returns, the program exits with code `0` (success). `std::process::exit(1)` exits with a failure code, which scripts and CI read.

## Code in `main.rs`
- `build_kind()` returns `"debug"` or `"release"` using `cfg!(debug_assertions)`.
- `binary_name(source, windows)` turns `"hello.rs"` into `"hello"` or `"hello.exe"`, the way `rustc` names its output.
- `count_lines_of_code(text)` counts lines that aren't blank or comments, a first taste of reading a source file as data.

## Exercise
Write `binary_name(source: &str, windows: bool) -> String`. `"hello.rs"` becomes `"hello"`, or `"hello.exe"` when `windows` is true. A name without `.rs` stays as it is. Then build the program twice, once plain and once with `-O`, and check what `build_kind()` prints each time.

## Run it
```bash
cd days/day001b
rustc --edition 2021 --test main.rs -o /tmp/day001b_test && /tmp/day001b_test
rustc --edition 2021 main.rs -o /tmp/day001b && /tmp/day001b
rustc --edition 2021 -O main.rs -o /tmp/day001b_fast && /tmp/day001b_fast
```
