# Day 062: Futures & Polling

**Goal:** write a `Future` by hand, see exactly when it is polled, and run two futures at the same time with a join.

## Theory
- `Future` is a trait with one method: `fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output>`.
- Return `Poll::Ready(value)` when done. Return `Poll::Pending` when not, but only after making sure the waker in `cx` will be called later. A future that returns Pending and never wakes anyone hangs forever.
- `cx.waker().wake_by_ref()` asks to be polled again soon. A timer or a socket would instead keep the waker and call it when the event happens.
- `Pin` promises the future won't move in memory once polling starts. That matters because async blocks can hold references into themselves. `Box::pin(fut)` or `pin!(fut)` pins one; most hand-written futures are `Unpin` and can use `self.get_mut()`.
- An `async fn` compiles into a state machine that implements `Future` for you; each `.await` is a point where it can return Pending.
- **Join** polls several futures until all finish, so their waits overlap. That's how one thread makes progress on many tasks. `tokio::join!` and `futures::join!` do this.

## Code in `main.rs`
- `YieldNow` returns Pending once, waking itself, then Ready. It hands control back to the executor.
- `Counted` wraps any future and counts how many times it was polled.
- `Join` polls two boxed futures and keeps whichever result arrives first until the other is done.
- `step_task` logs `a1, a2, ...` and yields between steps; joining two of them shows the steps taking turns.

## Exercise
Write `JoinAll` that takes a `Vec` of boxed futures and returns all their outputs in the original order. Test it with three `step_task`s of different lengths.

## Run it
```bash
cd days/day062
rustc --edition 2021 --test main.rs -o /tmp/day062_test && /tmp/day062_test
rustc --edition 2021 main.rs -o /tmp/day062 && /tmp/day062
```
