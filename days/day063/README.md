# Day 063: Async Channels

**Goal:** run several async tasks on one thread with a small task executor, and let them talk through an async channel.

## Theory
- A **task** is a future the executor owns and runs to the end on its own, like a lightweight thread. `tokio::spawn` creates one.
- A real executor keeps a **ready queue**. A task's waker puts the task's id back on that queue; the executor polls only tasks that were woken, instead of polling everything in a loop.
- An **async channel** is like `mpsc` from Day 52, but `recv().await` doesn't block the thread. If no message is waiting, the receiver stores its waker and returns Pending; `send` wakes it.
- When all senders are dropped, `recv()` returns `None` and the receiving loop ends, just like the threaded version.
- Because everything here runs on one thread, the channel can use `Rc<RefCell<..>>`. Tokio's channels use atomics and locks so tasks can move between threads.
- Real channels are usually **bounded** (`tokio::sync::mpsc::channel(100)`): a full channel makes `send().await` wait, which slows down a fast producer.

## Code in `main.rs`
- `Executor` stores tasks in a `Vec` and ids of tasks ready to run in a shared queue. `TaskWaker` pushes its task's id back on the queue when woken.
- `channel()` returns a `Sender` and `Receiver`. `Receiver::recv()` is a future that returns the next message, or `None` once every sender is gone.
- `main` spawns two producers and one consumer; the consumer sums what arrives.

## Exercise
Add a `len()` method to `Receiver` that returns how many messages are waiting, and a test where a producer sends three messages before the consumer starts reading.

## Run it
```bash
cd days/day063
rustc --edition 2021 --test main.rs -o /tmp/day063_test && /tmp/day063_test
rustc --edition 2021 main.rs -o /tmp/day063 && /tmp/day063
```
