// Day 069: Rate limiting
// Token bucket (bursts up to capacity, steady average rate), fixed window and
// sliding window log. Time is passed in, so tests never sleep.
use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone)]
pub struct TokenBucket {
    capacity: f64,
    per_ms: f64, // tokens added per millisecond
    tokens: f64,
    last_ms: u64,
}

impl TokenBucket {
    pub fn new(capacity: u32, per_second: f64, now_ms: u64) -> Self {
        TokenBucket {
            capacity: capacity as f64,
            per_ms: per_second / 1000.0,
            tokens: capacity as f64,
            last_ms: now_ms,
        }
    }

    fn refill(&mut self, now_ms: u64) {
        let elapsed = now_ms.saturating_sub(self.last_ms) as f64;
        self.tokens = (self.tokens + elapsed * self.per_ms).min(self.capacity);
        self.last_ms = now_ms.max(self.last_ms);
    }

    /// Ok if allowed, otherwise how many ms until a token is ready.
    pub fn try_take(&mut self, now_ms: u64) -> Result<(), u64> {
        self.refill(now_ms);
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            Ok(())
        } else {
            Err(((1.0 - self.tokens) / self.per_ms).ceil() as u64)
        }
    }
}

pub struct Limiter {
    capacity: u32,
    per_second: f64,
    buckets: HashMap<String, TokenBucket>,
}

impl Limiter {
    pub fn new(capacity: u32, per_second: f64) -> Self {
        Limiter {
            capacity,
            per_second,
            buckets: HashMap::new(),
        }
    }

    /// Returns an HTTP-style status: 200, or 429 with the wait in ms.
    pub fn check(&mut self, user: &str, now_ms: u64) -> (u16, u64) {
        let (cap, rate) = (self.capacity, self.per_second);
        let bucket = self
            .buckets
            .entry(user.to_string())
            .or_insert_with(|| TokenBucket::new(cap, rate, now_ms));
        match bucket.try_take(now_ms) {
            Ok(()) => (200, 0),
            Err(wait) => (429, wait),
        }
    }
}

pub struct FixedWindow {
    limit: u32,
    window_ms: u64,
    counts: HashMap<(String, u64), u32>,
}

impl FixedWindow {
    pub fn new(limit: u32, window_ms: u64) -> Self {
        FixedWindow {
            limit,
            window_ms,
            counts: HashMap::new(),
        }
    }
    pub fn allow(&mut self, user: &str, now_ms: u64) -> bool {
        let window = now_ms / self.window_ms;
        let n = self.counts.entry((user.to_string(), window)).or_insert(0);
        if *n < self.limit {
            *n += 1;
            true
        } else {
            false
        }
    }
}

/// Exercise: exact limit over any window, one timestamp per call.
pub struct SlidingWindowLog {
    limit: usize,
    window_ms: u64,
    calls: HashMap<String, VecDeque<u64>>,
}

impl SlidingWindowLog {
    pub fn new(limit: usize, window_ms: u64) -> Self {
        SlidingWindowLog {
            limit,
            window_ms,
            calls: HashMap::new(),
        }
    }
    pub fn allow(&mut self, user: &str, now_ms: u64) -> bool {
        let log = self.calls.entry(user.to_string()).or_default();
        while log
            .front()
            .is_some_and(|&t| now_ms.saturating_sub(t) >= self.window_ms)
        {
            log.pop_front();
        }
        if log.len() < self.limit {
            log.push_back(now_ms);
            true
        } else {
            false
        }
    }
}

fn main() {
    // 3 calls of burst, then 1 call per second.
    let mut limiter = Limiter::new(3, 1.0);
    for t in [0, 10, 20, 30, 500, 1100, 1200, 2200] {
        let (status, wait) = limiter.check("asha", t);
        println!(
            "t={t:>4}ms asha -> {status}{}",
            if status == 429 {
                format!(" retry in {wait}ms")
            } else {
                String::new()
            }
        );
    }
    println!("ravi has his own bucket: {:?}", limiter.check("ravi", 30));

    let mut fixed = FixedWindow::new(5, 1000);
    let mut sliding = SlidingWindowLog::new(5, 1000);
    let times: Vec<u64> = (0..5)
        .map(|i| 990 + i)
        .chain((0..5).map(|i| 1000 + i))
        .collect();
    let f = times.iter().filter(|&&t| fixed.allow("u", t)).count();
    let s = times.iter().filter(|&&t| sliding.allow("u", t)).count();
    println!("10 calls across a boundary: fixed window let {f} through, sliding log let {s}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bucket_allows_burst_then_waits() {
        let mut b = TokenBucket::new(2, 1.0, 0);
        assert!(b.try_take(0).is_ok());
        assert!(b.try_take(0).is_ok());
        assert_eq!(b.try_take(0), Err(1000));
        assert_eq!(b.try_take(400), Err(600));
        assert!(b.try_take(1000).is_ok());
    }

    #[test]
    fn bucket_never_exceeds_capacity() {
        let mut b = TokenBucket::new(3, 10.0, 0);
        let allowed = (0..10).filter(|_| b.try_take(60_000).is_ok()).count();
        assert_eq!(allowed, 3, "a long idle period still only gives 3");
    }

    #[test]
    fn users_are_separate() {
        let mut l = Limiter::new(1, 1.0);
        assert_eq!(l.check("a", 0).0, 200);
        assert_eq!(l.check("a", 1).0, 429);
        assert_eq!(l.check("b", 1).0, 200);
    }

    #[test]
    fn fixed_window_resets() {
        let mut w = FixedWindow::new(2, 1000);
        assert!(w.allow("u", 0) && w.allow("u", 999));
        assert!(!w.allow("u", 999));
        assert!(w.allow("u", 1000));
    }

    #[test]
    fn sliding_log_closes_the_boundary_gap() {
        let times: Vec<u64> = (990..995).chain(1000..1005).collect();
        let mut fixed = FixedWindow::new(5, 1000);
        let mut sliding = SlidingWindowLog::new(5, 1000);
        assert_eq!(times.iter().filter(|&&t| fixed.allow("u", t)).count(), 10);
        assert_eq!(times.iter().filter(|&&t| sliding.allow("u", t)).count(), 5);
        assert!(
            sliding.allow("u", 1990),
            "the oldest call has left the window"
        );
    }
}
