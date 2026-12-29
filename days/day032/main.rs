// Day 032: Generics in Functions
// A generic function works for many types: `fn largest<T: PartialOrd>(..)`.
// The compiler makes a separate copy for each type you use (monomorphisation),
// so generics cost nothing at run time.

/// Largest item of any comparable type.
pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut iter = items.iter().copied();
    let mut max = iter.next()?;
    for x in iter {
        if x > max {
            max = x;
        }
    }
    Some(max)
}

/// Clamp any ordered value into [low, high].
pub fn clamp<T: PartialOrd>(value: T, low: T, high: T) -> T {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}

/// Two type parameters: pair each key with a value.
pub fn zip_pairs<K: Clone, V: Clone>(keys: &[K], values: &[V]) -> Vec<(K, V)> {
    keys.iter().cloned().zip(values.iter().cloned()).collect()
}

/// Exercise: count items matching a test, for any type.
pub fn count_where<T>(items: &[T], test: impl Fn(&T) -> bool) -> usize {
    let mut n = 0;
    for item in items {
        if test(item) {
            n += 1;
        }
    }
    n
}

fn main() {
    println!("{:?}", largest(&[12, 48, 7, 130]));
    println!("{:?}", largest(&[0.25, 0.75, 0.5]));
    println!("{:?}", largest(&['a', 'z', 'm']));
    println!("{:?}", largest::<u8>(&[])); // turbofish names T explicitly
    println!("{}", clamp(95, 0, 80));
    println!("{}", clamp("m", "a", "k"));
    println!("{:?}", zip_pairs(&["Asha", "Ravi"], &[72, 91]));
    println!("{}", count_where(&[12, 48, 7, 130], |&n| n > 40));
    println!(
        "{}",
        count_where(&["main.rs", "notes.txt", "lib.rs"], |s| s.ends_with(".rs"))
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn largest_works_for_several_types() {
        assert_eq!(largest(&[3, 9, 1]), Some(9));
        assert_eq!(largest(&[1.5, -2.0]), Some(1.5));
        assert_eq!(largest::<i32>(&[]), None);
    }

    #[test]
    fn clamps() {
        assert_eq!(clamp(5, 0, 10), 5);
        assert_eq!(clamp(-1, 0, 10), 0);
        assert_eq!(clamp(2.5, 0.0, 1.0), 1.0);
    }

    #[test]
    fn zips_and_counts() {
        assert_eq!(zip_pairs(&[1, 2, 3], &["a", "b"]), vec![(1, "a"), (2, "b")]);
        assert_eq!(count_where(&[1, 2, 3, 4], |x| x % 2 == 0), 2);
    }
}
