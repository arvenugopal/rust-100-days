// Day 044: Test assertions & should_panic
// assert_eq!/assert_ne! show both values on failure. should_panic checks that
// code panics, and tests that return Result can use `?`.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Percentage(u8);

impl Percentage {
    /// Panics on values above 100: callers promised not to pass them.
    pub fn new(value: u8) -> Self {
        assert!(value <= 100, "percentage must be 0..=100, got {value}");
        Percentage(value)
    }

    /// The non-panicking version for values that come from users.
    pub fn try_new(value: u8) -> Result<Self, String> {
        if value <= 100 {
            Ok(Percentage(value))
        } else {
            Err(format!("percentage must be 0..=100, got {value}"))
        }
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.0 as u32 / 100
    }
}

pub fn average(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    Some(values.iter().sum::<f64>() / values.len() as f64)
}

/// Exercise: integer division that panics on zero with a clear message.
pub fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("divide by zero");
    }
    a / b
}

fn main() {
    let discount = Percentage::new(15);
    println!("15% of 2000 = {}", discount.of(2000));
    println!("try_new(120) = {:?}", Percentage::try_new(120));
    println!("average = {:?}", average(&[1.0, 2.0, 4.0]));
    println!("10 / 3 = {}", divide(10, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentage_of_amount() {
        for (pct, amount, want) in [(10, 200, 20), (50, 7, 3), (100, 9, 9)] {
            assert_eq!(Percentage::new(pct).of(amount), want, "{pct}% of {amount}");
        }
    }

    #[test]
    fn different_values_differ() {
        assert_ne!(Percentage::new(10), Percentage::new(11));
    }

    #[test]
    #[should_panic(expected = "percentage must be 0..=100")]
    fn new_panics_above_100() {
        Percentage::new(101);
    }

    #[test]
    fn try_new_returns_error_instead() -> Result<(), String> {
        let p = Percentage::try_new(40)?; // `?` works because the test returns Result
        assert_eq!(p.of(50), 20);
        assert!(Percentage::try_new(200).is_err());
        Ok(())
    }

    #[test]
    fn float_average_within_tolerance() {
        let avg = average(&[0.1, 0.2, 0.3]).unwrap();
        assert!((avg - 0.2).abs() < 1e-9, "got {avg}");
        assert_eq!(average(&[]), None);
    }

    #[test]
    #[should_panic(expected = "divide by zero")]
    fn divide_by_zero_panics() {
        divide(1, 0);
    }

    #[test]
    fn divide_rounds_toward_zero() {
        assert_eq!(divide(7, 2), 3);
        assert_eq!(divide(-7, 2), -3);
    }

    #[test]
    #[ignore = "slow: run with --ignored"]
    fn many_averages() {
        let values: Vec<f64> = (1..=1_000_000).map(f64::from).collect();
        assert_eq!(average(&values), Some(500_000.5));
    }
}
