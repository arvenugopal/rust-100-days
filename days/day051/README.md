# Day 051: Spawning Threads

**Goal:** start threads, get their results back with `join`, and borrow local data with scoped threads.

## Theory
- `thread::spawn(closure)` starts a new OS thread and returns a `JoinHandle`. `handle.join()` waits for it and gives back the closure's return value.
- A spawned thread may outlive the function that started it, so its closure must own everything it uses: write `move || ...`.
- If you never join, `main` can finish first and the program exits, killing the other threads.
- `join()` returns `Err` if the thread panicked. A panic in one thread doesn't crash the others.
- `thread::scope(|s| { s.spawn(...); })` starts threads that are guaranteed to finish before the scope ends. Because of that, they may **borrow** local variables, with no `move` and no `Arc`.
- `thread::available_parallelism()` tells you how many threads the machine can run at once. More threads than that rarely helps CPU-bound work.
- `thread::sleep(Duration)` pauses the current thread. Use it in demos, not to wait for other threads (use `join` or channels).

## Code in `main.rs`
- `sum_of_squares_parallel` splits a range across threads and adds up what they return.
- `count_primes_scoped` uses `thread::scope` so each thread can borrow its slice of a local `Vec` without `Arc`.
- `run_and_catch` shows that `join` reports a panic instead of crashing the program.

## Exercise
Write `max_parallel(numbers, threads)` with `thread::scope` that returns the largest number, each thread finding the max of its slice. Test it against `numbers.iter().max()`.

## Run it
```bash
cd days/day051
rustc --edition 2021 --test main.rs -o /tmp/day051_test && /tmp/day051_test
rustc --edition 2021 main.rs -o /tmp/day051 && /tmp/day051
```
