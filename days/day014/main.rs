// Day 014: Array & Vec Slices
// &[T] is a borrowed view of part or all of an array or Vec. Functions that take
// &[T] accept both, so write them that way instead of &Vec<T>.

/// Sum any slice of samples: works for arrays, Vecs and sub-slices.
pub fn total(samples: &[u32]) -> u64 {
    let mut sum = 0u64;
    for &s in samples {
        sum += u64::from(s);
    }
    sum
}

/// The last `n` samples (or all of them if there are fewer).
pub fn last_n(samples: &[u32], n: usize) -> &[u32] {
    let start = samples.len().saturating_sub(n);
    &samples[start..]
}

/// Exercise: moving average over a window of `size`, one value per full window.
pub fn moving_average(samples: &[u32], size: usize) -> Vec<f64> {
    if size == 0 {
        return Vec::new();
    }
    samples
        .windows(size)
        .map(|w| total(w) as f64 / size as f64)
        .collect()
}

fn main() {
    let arr = [10, 20, 30, 40, 50];
    let v = vec![5, 15, 25];
    println!("array total {}", total(&arr));
    println!("vec total {}", total(&v));
    println!("middle three {:?} -> {}", &arr[1..4], total(&arr[1..4]));
    println!("last two {:?}", last_n(&arr, 2));

    let (head, tail) = arr.split_at(2);
    println!("split_at(2): {head:?} | {tail:?}");

    let temps = [31, 30, 35, 29, 28, 30];
    println!("3-sample moving average {:?}", moving_average(&temps, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals() {
        assert_eq!(total(&[1, 2, 3]), 6);
        let v: Vec<u32> = (10..=20).step_by(10).collect(); // a real Vec
        assert_eq!(total(&v), 30);
        assert_eq!(total(&[]), 0);
    }

    #[test]
    fn last_n_slices() {
        assert_eq!(last_n(&[1, 2, 3, 4], 2), &[3, 4]);
        assert_eq!(last_n(&[1, 2], 5), &[1, 2]);
    }

    #[test]
    fn moving_averages() {
        assert_eq!(moving_average(&[2, 4, 6, 8], 2), vec![3.0, 5.0, 7.0]);
        assert!(moving_average(&[1, 2], 3).is_empty());
        assert!(moving_average(&[1, 2], 0).is_empty());
    }
}
