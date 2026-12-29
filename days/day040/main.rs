// Day 040: Iterators & next()
// An iterator is anything with `fn next(&mut self) -> Option<Item>`. `for` loops
// call next() for you. Implement Iterator for your own type and you get every
// adapter (map, filter, take, sum, collect...) for free.

/// Fibonacci numbers: 0, 1, 1, 2, 3, 5 ... stops before u64 would overflow.
pub struct Fibonacci {
    current: Option<u64>,
    next: Option<u64>,
}

impl Fibonacci {
    pub fn new() -> Self {
        Fibonacci {
            current: Some(0),
            next: Some(1),
        }
    }
}

impl Default for Fibonacci {
    fn default() -> Self {
        Self::new()
    }
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let value = self.current?; // None here ends the iterator
        self.current = self.next;
        // checked_add gives None on overflow, so the sequence ends cleanly
        self.next = self.next.and_then(|n| value.checked_add(n));
        Some(value)
    }
}

/// Exercise: a countdown iterator: from n down to 1.
pub struct Countdown {
    remaining: u32,
}

impl Countdown {
    pub fn from(n: u32) -> Self {
        Countdown { remaining: n }
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.remaining == 0 {
            return None;
        }
        let n = self.remaining;
        self.remaining -= 1;
        Some(n)
    }
}

fn main() {
    let mut fib = Fibonacci::new();
    println!(
        "first by hand: {:?} {:?} {:?}",
        fib.next(),
        fib.next(),
        fib.next()
    );
    let first_ten: Vec<u64> = Fibonacci::new().take(10).collect();
    println!("first ten: {first_ten:?}");
    let even_sum: u64 = Fibonacci::new()
        .take_while(|&n| n < 4_000_000)
        .filter(|n| n % 2 == 0)
        .sum();
    println!("sum of even terms under 4 million: {even_sum}");
    println!("terms that fit in u64: {}", Fibonacci::new().count());

    for n in Countdown::from(3) {
        println!("{n}...");
    }
    println!("liftoff");

    let v: Vec<u32> = (1..=3).collect();
    let mut it = v.iter(); // the standard collections give iterators too
    println!(
        "{:?} {:?} {:?} {:?}",
        it.next(),
        it.next(),
        it.next(),
        it.next()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fibonacci_starts_right() {
        let v: Vec<u64> = Fibonacci::new().take(8).collect();
        assert_eq!(v, vec![0, 1, 1, 2, 3, 5, 8, 13]);
    }

    #[test]
    fn fibonacci_stops_without_overflow() {
        let all: Vec<u64> = Fibonacci::new().collect();
        assert_eq!(all.len(), 94); // F(0) to F(93) fit in u64
        assert_eq!(*all.last().unwrap(), 12_200_160_415_121_876_738);
    }

    #[test]
    fn countdown() {
        assert_eq!(Countdown::from(3).collect::<Vec<_>>(), vec![3, 2, 1]);
        assert_eq!(Countdown::from(0).next(), None);
        assert_eq!(Countdown::from(4).sum::<u32>(), 10);
    }
}
