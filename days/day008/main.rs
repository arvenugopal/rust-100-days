// Day 008: Loops (loop, while, for)
// `loop` runs until `break` and can return a value. `while` checks a condition.
// `for` walks a range or an iterator, which is what you use most of the time.

/// Exponential backoff delays in ms: base, base*2, base*4 ... capped at `max_ms`.
pub fn backoff_schedule(base_ms: u64, max_ms: u64, attempts: usize) -> Vec<u64> {
    let mut delays = Vec::new();
    let mut delay = base_ms;
    while delays.len() < attempts {
        delays.push(delay.min(max_ms));
        delay = delay.saturating_mul(2);
    }
    delays
}

/// `loop` with a value: the first attempt number at which `ok(attempt)` is true.
pub fn first_success(max: u32, ok: fn(u32) -> bool) -> Option<u32> {
    let mut attempt = 0;
    loop {
        attempt += 1;
        if attempt > max {
            break None;
        }
        if ok(attempt) {
            break Some(attempt);
        }
    }
}

/// Exercise: first free port in [start, end] that is not in `used`.
/// Written as a plain `for` on purpose; the iterator form `(start..=end).find(..)` comes on Day 40.
#[allow(clippy::manual_find)]
pub fn first_free_port(start: u16, end: u16, used: &[u16]) -> Option<u16> {
    for port in start..=end {
        if !used.contains(&port) {
            return Some(port);
        }
    }
    None
}

fn main() {
    println!("backoff: {:?}", backoff_schedule(100, 2_000, 6));
    println!("first success: {:?}", first_success(5, |n| n == 3));
    println!(
        "free port: {:?}",
        first_free_port(8000, 8005, &[8000, 8001, 8003])
    );

    // Labelled break leaves the outer loop from inside the inner one.
    'racks: for rack in 1..=3 {
        for slot in 1..=4 {
            if rack == 2 && slot == 3 {
                println!("found spare slot at rack {rack} slot {slot}");
                break 'racks;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_doubles_and_caps() {
        assert_eq!(
            backoff_schedule(100, 1_000, 6),
            vec![100, 200, 400, 800, 1_000, 1_000]
        );
        assert!(backoff_schedule(100, 1_000, 0).is_empty());
    }

    #[test]
    fn loop_returns_value() {
        assert_eq!(first_success(5, |n| n == 3), Some(3));
        assert_eq!(first_success(2, |n| n == 3), None);
    }

    #[test]
    fn free_ports() {
        assert_eq!(first_free_port(8000, 8005, &[8000, 8001]), Some(8002));
        assert_eq!(first_free_port(8000, 8001, &[8000, 8001]), None);
    }
}
