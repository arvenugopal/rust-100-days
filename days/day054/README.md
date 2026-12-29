# Day 054: Command-Line Args

**Goal:** read command-line arguments and turn them into a typed settings struct with clear errors.

## Theory
- `std::env::args()` gives the program's arguments as `String`s. The first one is the program's own path, so skip it.
- Keep the parsing in a function that takes a slice of strings, such as `parse_args(&[String])`. `main` passes in the real arguments, and tests pass in whatever they like.
- Turn the strings into a struct with proper types (`u32`, `bool`, an enum) as early as possible. The rest of the program then never sees raw text.
- Report mistakes with a message that says what was wrong, and print usage help. Exit with a non-zero code on error: `std::process::exit(2)`.
- Common shapes: flags (`--verbose`), options with a value (`--count 3` or `--count=3`), and positional arguments (a file name).
- In real projects the `clap` crate does all of this, including `--help`, from a struct with attributes. Writing it once by hand shows what `clap` does for you.

## Code in `main.rs`
- `Options` holds the parsed settings: a name, a repeat count, an uppercase flag and an output style.
- `parse_args` reads flags, `--key value` and `--key=value` forms, and one positional name, returning `Result<Options, String>`.
- `main` passes `env::args().skip(1)` to the parser, prints usage and exits with code 2 on an error.
- Try `rustc ... && /tmp/day054 --count 2 --upper Asha`.

## Exercise
Add a `--sep <text>` option (default a single space) that is placed between repeated greetings, and a test for `--sep=,`.

## Run it
```bash
cd days/day054
rustc --edition 2021 --test main.rs -o /tmp/day054_test && /tmp/day054_test
rustc --edition 2021 main.rs -o /tmp/day054 && /tmp/day054
```
