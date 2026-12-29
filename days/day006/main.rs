// Day 006: Functions & Return Values
// Parameters always have types. The return type follows ->. A block's last
// expression (no semicolon) is its value; `return` is for leaving early.

/// Bill total: price times quantity, minus a percentage discount.
pub fn bill_total(price: f64, quantity: u32, discount_percent: f64) -> f64 {
    if quantity == 0 {
        return 0.0; // early return
    }
    let gross = price * f64::from(quantity);
    gross - gross * discount_percent / 100.0 // no semicolon: this is the return value
}

/// Return two values at once with a tuple.
pub fn split_seconds(total: u64) -> (u64, u64) {
    (total / 60, total % 60)
}

/// Exercise: convert Celsius to Fahrenheit.
pub fn to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

fn main() {
    println!("bill: {:.2}", bill_total(250.0, 4, 10.0));
    let (m, s) = split_seconds(125);
    println!("125 s = {m} min {s} s");
    println!("37 °C = {:.1} °F", to_fahrenheit(37.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bills() {
        assert!((bill_total(250.0, 4, 10.0) - 900.0).abs() < 1e-9);
        assert_eq!(bill_total(250.0, 0, 10.0), 0.0);
    }

    #[test]
    fn splits_time() {
        assert_eq!(split_seconds(125), (2, 5));
    }

    #[test]
    fn temperatures() {
        assert_eq!(to_fahrenheit(100.0), 212.0);
        assert_eq!(to_fahrenheit(-40.0), -40.0);
    }
}
