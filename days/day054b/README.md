# Day 054b (bonus): Mini App: a Grade Report Tool

**Goal:** put the basics together in one small, complete command-line program: modules, reading a file, two interchangeable rules behind a trait, a streamed report, and tests for each part. Days 23 (modules), 34 (traits), 43 (tests), 53 (files) and 54 (command-line args) each showed one piece; this lesson joins them.

## Words to know
- **Module (`mod`):** a named box for related code. Here all modules sit in one file; in a Cargo project each would be its own file (`src/parse.rs`, ...).
- **Policy:** a rule that can be swapped. We have two grading rules behind one trait.
- **Stream:** write output line by line as you go, instead of building one giant string first.
- **CSV:** "comma-separated values", a plain text table: `asha,91`.

## What the tool does
```text
$ ./day054b marks.csv --policy curve
name         score  grade
asha            91  A
ravi            58  C
...
summary: 6 students, average 72.5, highest asha (91)
```

- Input: a CSV file with `name,score` lines. Blank lines and lines starting with `#` are skipped. A bad line stops the program with a clear message and the line number.
- `--policy fixed` (default): A for 85+, B for 70+, C for 50+, otherwise F.
- `--policy curve`: grade relative to the class average: A for 10 or more above it, B for 0 to 10 above it, C for up to 15 below it, otherwise F.
- With no file argument it uses a small built-in sample so you can run it straight away.

## How the code is organised
```text
main.rs
 ├─ mod parse    read "name,score" lines into Student values, with line-numbered errors
 ├─ mod policy   trait GradePolicy + FixedPolicy + CurvePolicy
 ├─ mod report   write the table and summary to any io::Write (a file, stdout, or a Vec in tests)
 └─ mod cli      turn the argument list into a Config
```

**Why `report` takes `&mut impl Write`:** the same function writes to the terminal in `main` and to a `Vec<u8>` in tests, so the test can read exactly what a user would see.

**Why `BufWriter`:** writing to the terminal one line at a time is slow, because each write is a system call. `BufWriter` collects output in memory and writes it in big chunks. Call `flush()` at the end (it also flushes when dropped).

**Errors:** each module returns `Result` with a plain `String` message, and `main` prints it and exits with code 1. Day 27 shows how to turn these into proper error enums.

## Exercise
1. Add a third policy, `PassFail`, that gives `P` for 50 and above and `F` below, and make `--policy passfail` choose it.
2. Add a `--min N` option that leaves students below `N` out of the table but still counts them in the summary.
Write a test for each before you change the code.

## Run it
```bash
cd days/day054b
rustc --edition 2021 --test main.rs -o /tmp/day054b_test && /tmp/day054b_test
rustc --edition 2021 main.rs -o /tmp/day054b && /tmp/day054b
printf 'asha,91\nravi,58\nmeena,77\n' > /tmp/marks.csv
/tmp/day054b /tmp/marks.csv --policy curve
```
