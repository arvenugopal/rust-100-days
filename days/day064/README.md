# Day 064: Timeouts & Cancellation

**Goal:** put a time limit on async work, and cancel work cleanly by dropping its future or with a cancel flag.

## Theory
- A **timeout** races two futures: the work and a timer. Whichever finishes first decides the result: `Ok(value)` or `Err(Elapsed)`. `tokio::time::timeout` works this way.
- A timer future stores its deadline. On its first poll it arranges a wake-up at that time (here, a helper thread sleeps and then calls `waker.wake()`).
- In Rust, **dropping a future cancels it**. When the timeout wins, the unfinished work future is dropped, and its `Drop` code runs, so clean-up still happens.
- Cancellation only happens at `.await` points. Code between two awaits always runs to the end.
- Sometimes you want a softer stop: a shared **cancel flag** (`Arc<AtomicBool>`) that the task checks between steps, so it can save what it has done and exit on its own.
- Pick a timeout for every outside call (web requests, database queries). Without one, a single stuck call can hold up everything behind it.

## Code in `main.rs`
- `sleep(duration)` is a timer future; `block_on` from Day 61 drives everything.
- `Timeout` polls the work first and the timer second, returning `Err(Elapsed)` if the timer finishes first.
- `Job` holds a name and records `"<name> cleaned up"` in its `Drop`, so you can see the cancelled job tidy up.
- `count_until_cancelled` checks a `CancelFlag` between steps and returns how far it got.

## Exercise
Write `race(a, b)` that returns `Either::Left(value)` or `Either::Right(value)` for whichever future finishes first, dropping the other one. Test it with two sleeps of different lengths.

## Run it
```bash
cd days/day064
rustc --edition 2021 --test main.rs -o /tmp/day064_test && /tmp/day064_test
rustc --edition 2021 main.rs -o /tmp/day064 && /tmp/day064
```
