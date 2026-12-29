# Day 049: Arc<T> Thread-Safe Sharing

**Goal:** share read-only data across threads with `Arc<T>`.

## Theory
- `Arc<T>` is `Rc<T>` for threads. The A stands for atomic: the reference count is updated with atomic CPU instructions, so two threads can clone and drop at the same moment safely.
- `Arc::clone(&data)` gives each thread its own pointer to the same value. Move the clone into the thread with a `move` closure.
- `Arc` alone gives shared **read** access. To change the data from several threads, wrap it: `Arc<Mutex<T>>` (Day 50) or `Arc<AtomicU64>` for a single number.
- The compiler enforces this with two marker traits. `Send` means a value can move to another thread; `Sync` means `&T` can be shared between threads. `Rc` is neither, `Arc<T>` is both when `T` is.
- Atomic counting costs a little more than `Rc`, so use `Arc` only when threads are involved.
- `std::thread::scope` (Day 51) can borrow data without `Arc` when the threads end inside the scope.

## Code in `main.rs`
- `word_counts_parallel` splits a list of lines into chunks, and each thread counts words in its chunk while reading the same `Arc<Vec<String>>`.
- A shared `AtomicU64` counts how many lines were processed across all threads.
- `main` prints the strong count before and after the threads finish.

## Exercise
Write `longest_line_parallel(lines, threads)` that returns the length of the longest line, with each thread finding the longest in its chunk and the main thread taking the maximum of the results.

## Run it
```bash
cd days/day049
rustc --edition 2021 --test main.rs -o /tmp/day049_test && /tmp/day049_test
rustc --edition 2021 main.rs -o /tmp/day049 && /tmp/day049
```
