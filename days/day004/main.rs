// Day 004: Scalar Types
// Integers (i8..i128, u8..u128, isize/usize), floats (f32, f64), bool and char.
// Integer overflow panics in debug builds and wraps in release, so say what you want:
// checked_*, wrapping_* or saturating_*.

/// Take money out of a balance. None if the balance can't cover it.
pub fn withdraw(balance: u32, amount: u32) -> Option<u32> {
    balance.checked_sub(amount)
}

/// Exercise: n! (factorial) that returns None instead of overflowing.
pub fn factorial(n: u32) -> Option<u64> {
    let mut result: u64 = 1;
    for i in 2..=u64::from(n) {
        result = result.checked_mul(i)?; // ? stops at the first overflow (Day 26 explains ?)
    }
    Some(result)
}

/// Percentage as f64.
pub fn percentage(part: u64, total: u64) -> f64 {
    if total == 0 {
        return 0.0;
    }
    part as f64 / total as f64 * 100.0
}

fn main() {
    let small: u8 = 255;
    println!("u8 max {small}, wrapping +1 = {}", small.wrapping_add(1));
    println!("saturating +1 = {}", small.saturating_add(1));
    println!("checked +1 = {:?}", small.checked_add(1));

    let done: bool = true;
    let tick: char = '✓'; // char is a Unicode scalar value, 4 bytes
    println!("done: {done} {tick}");

    println!("withdraw 300 of 1000 -> {:?}", withdraw(1000, 300));
    println!("withdraw 3000 of 1000 -> {:?}", withdraw(1000, 3000));
    println!("20! = {:?}, 21! = {:?}", factorial(20), factorial(21));
    println!("{:.1}% done", percentage(3, 8));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn withdrawals() {
        assert_eq!(withdraw(1000, 300), Some(700));
        assert_eq!(withdraw(1000, 1000), Some(0));
        assert_eq!(withdraw(1000, 1001), None);
    }

    #[test]
    fn factorials() {
        assert_eq!(factorial(0), Some(1));
        assert_eq!(factorial(5), Some(120));
        assert_eq!(factorial(20), Some(2_432_902_008_176_640_000));
        assert_eq!(factorial(21), None);
    }

    #[test]
    fn percentages() {
        assert!((percentage(1, 4) - 25.0).abs() < f64::EPSILON);
        assert_eq!(percentage(5, 0), 0.0);
    }
}
