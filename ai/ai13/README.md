# AI 13: Measuring Speed

**Goal:** time code properly, so you know which change really makes a model faster, and learn the two speed-ups that matter most for number crunching: release builds and memory-friendly loops.

## Words to know
- **Benchmark:** a program that measures how long some code takes.
- **Warm-up:** runs done before timing starts, so caches and the CPU's clock speed settle.
- **Median:** the middle value of sorted timings. Less affected by one slow run (another program, a page fault) than the average.
- **Optimiser:** the part of the compiler that rewrites your code to run faster in a release build. It can also delete work whose result is never used.
- **Cache:** small, very fast memory inside the CPU that holds recently used data. Reading memory in order keeps it full of useful data.

## Theory
**Rule 1: always measure a release build.** `rustc -O` (or `cargo run --release`) is often 10 to 50 times faster than a debug build for loops over numbers. Timing a debug build tells you almost nothing about real speed.

**Rule 2: time it more than once.** One measurement is noise. Run a few warm-up rounds, then time many runs and report the **median** (and the minimum). `std::time::Instant::now()` and `.elapsed()` give precise timings.

**Rule 3: don't let the optimiser cheat.** If the result of a calculation is never used, a release build may skip the calculation entirely and report an impossibly fast time. Pass inputs and results through `std::hint::black_box`, which tells the compiler "assume this value is used in ways you can't see".

**Rule 4: check the answer, then the time.** A fast wrong answer is worthless. The tests check that the fast versions give the same results as the simple ones.

**Memory order matters.** Matrices are stored row after row (lesson 07). The textbook loop order `i, j, k` reads `B` down a *column*, jumping a whole row ahead in memory on every step, so the CPU keeps fetching data it then throws away. Swapping the two inner loops to `i, k, j` reads both `B` and the output *along rows*, in memory order. Same maths, same result, and typically several times faster for larger matrices, with no unsafe code and no extra crates.

**`f32` vs `f64`.** `f32` values are half the size, so twice as many fit in the cache and in each CPU vector instruction. That's one reason models use `f32`, at the cost of precision (lesson 12).

**Tools for real projects.** The `criterion` crate runs statistically careful benchmarks (`cargo bench`); `perf`, `cargo flamegraph` and Instruments show *where* the time goes. Measure before you optimise: the slow part is often not where you'd guess.

## Code in `main.rs`
- `Stats` and `measure(runs, f)` time a closure after warm-up and report min, median and mean.
- `matmul_ijk` (textbook order) and `matmul_ikj` (memory-friendly order) give identical results.
- `dot_f32` and `dot_f64`.
- `main` uses small matrices so it finishes quickly even in a debug build; set `SIZE=256` and build with `-O` to see the real difference.

## Exercise
Write `median(times: &mut Vec<Duration>) -> Duration` (sort, take the middle; for an even count, use the lower middle). Then run the program four ways, debug and `-O`, each with `SIZE=64` and `SIZE=256`, and write the four speed-ups down.

## Run it
```bash
cd ai/ai13
rustc --edition 2021 --test main.rs -o /tmp/ai13_test && /tmp/ai13_test
rustc --edition 2021 main.rs -o /tmp/ai13 && /tmp/ai13                      # debug
rustc --edition 2021 -O main.rs -o /tmp/ai13_fast && SIZE=256 /tmp/ai13_fast # release
```
