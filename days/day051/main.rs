// Day 051: Spawning threads
// thread::spawn runs a closure on a new thread; join waits for it and returns
// its value. thread::scope lets threads borrow local data safely.
use std::thread;
use std::time::Duration;

pub fn sum_of_squares_parallel(n: u64, threads: u64) -> u64 {
    let threads = threads.max(1);
    let step = n.div_ceil(threads).max(1);
    let mut handles = Vec::new();
    let mut start = 1;
    while start <= n {
        let end = (start + step - 1).min(n);
        handles.push(thread::spawn(move || {
            (start..=end).map(|x| x * x).sum::<u64>()
        }));
        start = end + 1;
    }
    handles.into_iter().map(|h| h.join().unwrap()).sum()
}

pub fn is_prime(n: u32) -> bool {
    n >= 2
        && (2..)
            .take_while(|d| d * d <= n)
            .all(|d| !n.is_multiple_of(d))
}

/// Scoped threads borrow `numbers` directly: no move, no Arc.
pub fn count_primes_scoped(numbers: &[u32], threads: usize) -> usize {
    let size = numbers.len().div_ceil(threads.max(1)).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = numbers
            .chunks(size)
            .map(|part| s.spawn(move || part.iter().filter(|&&n| is_prime(n)).count()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

/// Exercise: the largest number, found by several scoped threads.
pub fn max_parallel(numbers: &[i64], threads: usize) -> Option<i64> {
    let size = numbers.len().div_ceil(threads.max(1)).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = numbers
            .chunks(size)
            .map(|part| s.spawn(move || part.iter().copied().max()))
            .collect();
        handles.into_iter().filter_map(|h| h.join().unwrap()).max()
    })
}

/// join returns Err when the thread panicked; the rest of the program carries on.
pub fn run_and_catch(fail: bool) -> Result<&'static str, String> {
    thread::spawn(move || {
        if fail {
            panic!("worker gave up");
        }
        "worker finished"
    })
    .join()
    .map_err(|_| "worker panicked".to_string())
}

fn main() {
    let cores = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    println!("this machine can run {cores} threads at once");

    let worker = thread::spawn(|| {
        for i in 1..=3 {
            println!("  worker step {i}");
            thread::sleep(Duration::from_millis(5));
        }
        "done"
    });
    println!("main keeps going while the worker runs");
    println!("worker said {:?}", worker.join().unwrap());

    println!(
        "sum of squares 1..=1000: {}",
        sum_of_squares_parallel(1000, 4)
    );
    let numbers: Vec<u32> = (1..=10_000).collect();
    println!("primes up to 10000: {}", count_primes_scoped(&numbers, 4));
    println!("max: {:?}", max_parallel(&[3, -1, 42, 7], 2));
    println!("{:?}", run_and_catch(false));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parallel_sum_matches_formula() {
        let n = 1000;
        let formula = n * (n + 1) * (2 * n + 1) / 6;
        for t in [1, 3, 7, 2000] {
            assert_eq!(sum_of_squares_parallel(n, t), formula);
        }
    }

    #[test]
    fn primes() {
        assert!(is_prime(2) && is_prime(97));
        assert!(!is_prime(1) && !is_prime(91));
        let v: Vec<u32> = (1..=100).collect();
        assert_eq!(count_primes_scoped(&v, 3), 25);
    }

    #[test]
    fn max_matches_serial() {
        let v: Vec<i64> = (0..500).map(|i| (i * 7919) % 1009 - 500).collect();
        assert_eq!(max_parallel(&v, 4), v.iter().copied().max());
        assert_eq!(max_parallel(&[], 4), None);
    }

    #[test]
    fn panic_is_reported_not_spread() {
        assert_eq!(run_and_catch(false), Ok("worker finished"));
        assert_eq!(run_and_catch(true), Err("worker panicked".to_string()));
    }
}
