# Day 052: Message Passing (mpsc)

**Goal:** pass messages between threads with `mpsc` channels instead of sharing memory.

## Theory
- `mpsc::channel()` returns a `(Sender, Receiver)` pair. mpsc means **multiple producer, single consumer**: many threads can send, one thread receives.
- `tx.send(value)` moves the value into the channel. `rx.recv()` waits for the next value.
- Clone the sender (`tx.clone()`) to give each producer thread its own.
- When every sender has been dropped, `recv()` returns `Err` and `for msg in rx` ends. Drop the original `tx` in the main thread, or the loop waits forever.
- `rx.try_recv()` checks without waiting; `rx.recv_timeout(d)` waits at most `d`.
- `mpsc::sync_channel(n)` holds at most `n` messages; senders wait when it is full. That **backpressure** stops a fast producer from using up memory.
- A common pattern is a pool of workers: jobs go out on one channel, results come back on another.

## Code in `main.rs`
- `produce_and_collect` starts three producer threads that each send numbers, and the main thread collects them until all senders are gone.
- `worker_pool` sends jobs (words to measure) to workers over a shared channel and gathers the results on a second channel.
- `bounded_demo` uses `sync_channel(2)` and shows the sender waiting until the receiver catches up.

## Exercise
Write `pipeline(words)` with two threads: the first sends each word in uppercase, the second receives those, keeps the ones longer than 3 letters and sends them on. Return what reaches the end, in order.

## Run it
```bash
cd days/day052
rustc --edition 2021 --test main.rs -o /tmp/day052_test && /tmp/day052_test
rustc --edition 2021 main.rs -o /tmp/day052 && /tmp/day052
```
