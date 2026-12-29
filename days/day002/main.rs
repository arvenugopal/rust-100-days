// Day 002: Variables & Mutability
// `let` bindings are immutable unless marked `mut`. The compiler refuses to
// change an immutable value, so state only changes where you said it could.

/// Count how many attempts it takes until `succeeds_on` (1-based), up to `max_tries`.
pub fn attempts_until_success(succeeds_on: u32, max_tries: u32) -> u32 {
    let mut attempts = 0; // must be mut: it changes in the loop
    while attempts < max_tries {
        attempts += 1;
        if attempts == succeeds_on {
            break;
        }
    }
    attempts
}

/// Exercise: add up a list of numbers with one mutable accumulator.
pub fn sum(values: &[u32]) -> u64 {
    let mut total: u64 = 0;
    for v in values {
        total += u64::from(*v);
    }
    total
}

fn main() {
    let name = "Asha"; // immutable: never reassigned
    let mut score = 10;
    println!("{name} starts with {score}");
    score += 5; // allowed because `score` is mut
    println!("{name} now has {score}");

    println!("succeeded after {} attempts", attempts_until_success(3, 5));
    println!("sum = {}", sum(&[4, 8, 15, 16, 23, 42]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_at_first_success() {
        assert_eq!(attempts_until_success(3, 5), 3);
    }

    #[test]
    fn gives_up_at_max_tries() {
        assert_eq!(attempts_until_success(10, 4), 4);
    }

    #[test]
    fn sums() {
        assert_eq!(sum(&[4, 8, 15, 16, 23, 42]), 108);
        assert_eq!(sum(&[]), 0);
        // u64 accumulator: no overflow even past u32::MAX
        assert_eq!(sum(&[u32::MAX, 1]), 4_294_967_296);
    }
}
