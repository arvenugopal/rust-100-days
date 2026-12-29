# Day 069: Rate Limiting

**Goal:** limit how often each user can call you, with a token bucket and a fixed window, using a clock you can control in tests.

## Theory
- **Rate limiting** protects a service from one caller using it all up, by accident or on purpose. A rejected call gets **429 Too Many Requests**, ideally with `Retry-After` saying when to try again.
- **Token bucket**: each user has a bucket holding up to `capacity` tokens, refilled at `rate` tokens per second. A call takes one token; no token, no call. It allows short bursts up to the capacity but holds the long-run average to the rate.
- **Fixed window**: count calls per user in each window (say, each minute) and reject over the limit. Simple, but a caller can send double the limit across a window boundary.
- **Sliding window log**: keep the times of recent calls and count those within the last N seconds. Exact, but stores one entry per call.
- Keep one limiter per key (user id, API key or IP) in a `HashMap`.
- Pass the **current time in** (as milliseconds) instead of reading the clock inside. Tests can then step time forward exactly, with no sleeping and no flaky results.
- With several servers, the counts must live in a shared store (often Redis); the logic stays the same.

## Code in `main.rs`
- `TokenBucket` keeps fractional tokens and refills based on time passed since the last call. `try_take(now_ms)` returns `Ok(())` or `Err(wait_ms)`.
- `Limiter` holds one bucket per user.
- `FixedWindow` counts calls per user per window.
- `main` sends a burst of calls at fixed times and prints which pass.

## Exercise
Write `SlidingWindowLog` that allows at most `limit` calls in any `window_ms` period, by keeping each user's recent call times in a `VecDeque` and dropping the old ones. Test the case that fools the fixed window: 5 calls just before a boundary and 5 just after.

## Run it
```bash
cd days/day069
rustc --edition 2021 --test main.rs -o /tmp/day069_test && /tmp/day069_test
rustc --edition 2021 main.rs -o /tmp/day069 && /tmp/day069
```
