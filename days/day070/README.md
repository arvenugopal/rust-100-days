# Day 070: Retry with Backoff

**Goal:** retry calls that fail for temporary reasons, waiting longer each time, with a limit on tries and on total time.

## Theory
- Some failures fix themselves: a timeout, a busy server (503), a rate limit (429). Trying again after a pause often works. Others never will: bad input (400), not found (404), wrong password (401). Only retry the first kind.
- **Exponential backoff**: wait `base`, then `2 × base`, `4 × base` ... up to a **cap**, so a struggling service gets room to recover.
- **Jitter**: add randomness to each wait. Without it, many clients that failed together retry together and overload the service again. "Full jitter" picks a random wait between 0 and the backoff value.
- Always limit the **number of attempts** and the **total time** spent. A caller waiting forever is worse than a clear error.
- Only retry actions that are safe to repeat (**idempotent**): reading, or writing with an idempotency key. Retrying "charge the card" without one can charge twice.
- Pass the sleep function and the random source in, so tests run instantly and give the same result every time.
- Crates such as `backoff` or `tokio-retry` package this; the logic is what you see here.

## Code in `main.rs`
- `Policy` holds the attempt limit, base delay, cap and total budget.
- `backoff_ms(attempt)` gives the exponential delay; `Rng` is a tiny xorshift generator for jitter, seeded so results repeat.
- `retry(policy, op, sleep)` runs the operation, retries only `Err(Temporary)`, and returns the value, the last error, or `GaveUp` when the time budget is spent.
- `main` simulates a flaky service that fails twice and then works.

## Exercise
Add a `Retry-After` case: let the operation return `Err(Temporary { retry_after_ms: Some(n) })`, and when it does, wait exactly `n` ms (still capped) instead of the backoff value. Add a test.

## Run it
```bash
cd days/day070
rustc --edition 2021 --test main.rs -o /tmp/day070_test && /tmp/day070_test
rustc --edition 2021 main.rs -o /tmp/day070 && /tmp/day070
```
