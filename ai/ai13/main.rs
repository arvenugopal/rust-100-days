// AI 13: Measuring Speed
// Warm up, time many runs, report the median, keep results alive with
// black_box, and check answers before comparing speed.

use std::hint::black_box;
use std::time::{Duration, Instant};

#[derive(Debug)]
pub struct Stats {
    pub min: Duration,
    pub median: Duration,
    pub mean: Duration,
}

/// Exercise: the middle value (lower middle for an even count).
pub fn median(times: &mut [Duration]) -> Duration {
    times.sort();
    times[(times.len() - 1) / 2]
}

/// Run `f` a few times to warm up, then time `runs` runs.
pub fn measure(runs: usize, mut f: impl FnMut()) -> Stats {
    for _ in 0..3 {
        f();
    }
    let mut times: Vec<Duration> = (0..runs.max(1))
        .map(|_| {
            let start = Instant::now();
            f();
            start.elapsed()
        })
        .collect();
    let mean = times.iter().sum::<Duration>() / times.len() as u32;
    let median = median(&mut times);
    Stats {
        min: times[0],
        median,
        mean,
    }
}

/// Textbook order: reads `b` down a column (jumping through memory).
pub fn matmul_ijk(a: &[f32], b: &[f32], n: usize) -> Vec<f32> {
    let mut c = vec![0.0; n * n];
    for i in 0..n {
        for j in 0..n {
            let mut sum = 0.0;
            for k in 0..n {
                sum += a[i * n + k] * b[k * n + j];
            }
            c[i * n + j] = sum;
        }
    }
    c
}

/// Same maths, loops swapped: every inner read walks along a row.
pub fn matmul_ikj(a: &[f32], b: &[f32], n: usize) -> Vec<f32> {
    let mut c = vec![0.0; n * n];
    for i in 0..n {
        for k in 0..n {
            let a_ik = a[i * n + k];
            let b_row = &b[k * n..(k + 1) * n];
            let c_row = &mut c[i * n..(i + 1) * n];
            for (c_ij, b_kj) in c_row.iter_mut().zip(b_row) {
                *c_ij += a_ik * b_kj;
            }
        }
    }
    c
}

pub fn dot_f32(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

pub fn dot_f64(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Deterministic test data in [-1, 1).
pub fn data(len: usize, seed: u32) -> Vec<f32> {
    let mut s = seed;
    (0..len)
        .map(|_| {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (s >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0
        })
        .collect()
}

fn main() {
    let build = if cfg!(debug_assertions) {
        "debug (slow: try -O)"
    } else {
        "release"
    };
    let n: usize = std::env::var("SIZE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(64);
    println!("build: {build}, matrix size {n}x{n}");

    let (a, b) = (data(n * n, 1), data(n * n, 2));
    let slow = measure(5, || {
        black_box(matmul_ijk(black_box(&a), black_box(&b), n));
    });
    let fast = measure(5, || {
        black_box(matmul_ikj(black_box(&a), black_box(&b), n));
    });
    println!("i-j-k: median {:?} (min {:?})", slow.median, slow.min);
    println!("i-k-j: median {:?} (min {:?})", fast.median, fast.min);
    println!(
        "speed-up from loop order: {:.1}x",
        slow.median.as_secs_f64() / fast.median.as_secs_f64().max(1e-9)
    );

    let (x32, y32) = (data(1_000_000, 3), data(1_000_000, 4));
    let (x64, y64): (Vec<f64>, Vec<f64>) = x32
        .iter()
        .zip(&y32)
        .map(|(a, b)| (f64::from(*a), f64::from(*b)))
        .unzip();
    let t32 = measure(5, || {
        black_box(dot_f32(black_box(&x32), black_box(&y32)));
    });
    let t64 = measure(5, || {
        black_box(dot_f64(black_box(&x64), black_box(&y64)));
    });
    println!(
        "dot of 1,000,000: f32 {:?}, f64 {:?}",
        t32.median, t64.median
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_orders_agree() {
        for n in [1, 3, 8, 17] {
            let (a, b) = (data(n * n, 5), data(n * n, 6));
            let (slow, fast) = (matmul_ijk(&a, &b, n), matmul_ikj(&a, &b, n));
            for (s, f) in slow.iter().zip(&fast) {
                assert!((s - f).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn median_is_robust_to_one_slow_run() {
        let ms = Duration::from_millis;
        let mut times = vec![ms(10), ms(11), ms(500), ms(9), ms(10)];
        assert_eq!(median(&mut times), ms(10));
        let mut even = vec![ms(4), ms(1), ms(3), ms(2)];
        assert_eq!(median(&mut even), ms(2));
    }

    #[test]
    fn stats_are_ordered() {
        let s = measure(7, || {
            black_box((0..1000).sum::<u64>());
        });
        assert!(s.min <= s.median);
    }

    #[test]
    fn dots_agree_and_data_is_repeatable() {
        let (a, b) = (data(100, 7), data(100, 8));
        assert_eq!(a, data(100, 7));
        assert!(a.iter().all(|x| (-1.0..1.0).contains(x)));
        let a64: Vec<f64> = a.iter().map(|&x| f64::from(x)).collect();
        let b64: Vec<f64> = b.iter().map(|&x| f64::from(x)).collect();
        assert!((f64::from(dot_f32(&a, &b)) - dot_f64(&a64, &b64)).abs() < 1e-4);
    }
}
