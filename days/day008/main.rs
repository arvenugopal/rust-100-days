// Day 008: Loops (loop, while, for)
// `loop` runs until `break` and can return a value. `while` checks a condition.
// `for` walks a range or an iterator, which is what you use most of the time.

/// Doubling delays: base, base*2, base*4 ... capped at `max`.
pub fn doubling(base: u64, max: u64, count: usize) -> Vec<u64> {
    let mut out = Vec::new();
    let mut value = base;
    while out.len() < count {
        out.push(value.min(max));
        value = value.saturating_mul(2);
    }
    out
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

/// Exercise: the first free seat number in [1, count] that is not taken.
/// Written as a plain `for` on purpose; the iterator form `(1..=count).find(..)` comes on Day 40.
#[allow(clippy::manual_find)]
pub fn first_free_seat(count: u32, taken: &[u32]) -> Option<u32> {
    for seat in 1..=count {
        if !taken.contains(&seat) {
            return Some(seat);
        }
    }
    None
}

fn main() {
    println!("doubling: {:?}", doubling(100, 2_000, 6));
    println!("first success: {:?}", first_success(5, |n| n == 3));
    println!("free seat: {:?}", first_free_seat(10, &[1, 2, 4]));

    // Labelled break leaves the outer loop from inside the inner one.
    'rows: for row in 1..=3 {
        for col in 1..=4 {
            if row * col == 6 {
                println!("found 6 at row {row} col {col}");
                break 'rows;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles_and_caps() {
        assert_eq!(
            doubling(100, 1_000, 6),
            vec![100, 200, 400, 800, 1_000, 1_000]
        );
        assert!(doubling(100, 1_000, 0).is_empty());
    }

    #[test]
    fn loop_returns_value() {
        assert_eq!(first_success(5, |n| n == 3), Some(3));
        assert_eq!(first_success(2, |n| n == 3), None);
    }

    #[test]
    fn free_seats() {
        assert_eq!(first_free_seat(10, &[1, 2]), Some(3));
        assert_eq!(first_free_seat(2, &[1, 2]), None);
    }
}
