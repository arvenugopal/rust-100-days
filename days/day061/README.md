# Day 061: Async/Await Concepts

**Goal:** understand what `async` and `.await` do, and run async code with a tiny executor you write yourself.

## Theory
- An `async fn` doesn't run when you call it. It returns a **future**: a value that knows how to make progress and eventually produce the result.
- `.await` inside another async function says "run this future to completion here; if it has to wait, let something else run meanwhile".
- Futures need an **executor** (also called a runtime) to drive them. In real projects that's `tokio` (`#[tokio::main]`). The standard library has the pieces (`Future`, `Context`, `Waker`) but no executor, so this lesson builds the smallest one: `block_on`.
- The executor calls `poll`. The future answers `Poll::Ready(value)` or `Poll::Pending`. When it says Pending, it has arranged for the **waker** to be called once it can make progress, and the executor sleeps until then.
- Async is for programs that spend most of their time waiting (on the network, disk, timers) and want to wait on many things at once without one thread each. For heavy computing, use threads.
- `async { ... }` blocks make a future inline. Add `move` to take ownership of captured variables.
- Async code runs in order inside one future. Concurrency comes from combining futures (joining or selecting) or spawning tasks, which Days 62 to 64 cover.

## Code in `main.rs`
- `block_on` is the executor: it polls the future, and when the future is pending it parks the thread until a waker unparks it.
- `fetch_price` and `checkout_total` are async functions; `checkout_total` awaits `fetch_price` for each item.
- `main` shows that calling an async function does nothing until the future is run: the log only fills when `block_on` drives it.

## Exercise
Write `async fn apply_discount(total: u32, code: &str) -> u32` that awaits a `lookup_discount(code)` async function (10% for `SAVE10`, 0 otherwise), and call it from `checkout_total`. Add a test.

## Run it
```bash
cd days/day061
rustc --edition 2021 --test main.rs -o /tmp/day061_test && /tmp/day061_test
rustc --edition 2021 main.rs -o /tmp/day061 && /tmp/day061
```
