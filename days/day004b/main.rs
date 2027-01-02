// Day 004b (bonus): Numbers and Their Limits
// Every number type has a range. At the edge you choose what happens:
// an error, wrapping round, or stopping at the limit.

/// The four ways to handle `u8` overflow, side by side.
pub fn add_sensor_readings(a: u8, b: u8) -> (Option<u8>, u8, u8, (u8, bool)) {
    (
        a.checked_add(b),     // None if it doesn't fit
        a.wrapping_add(b),    // wraps round past 255 back to 0
        a.saturating_add(b),  // stops at 255
        a.overflowing_add(b), // wrapped value plus "did it overflow?"
    )
}

/// Convert to a byte only if the value fits; report the problem otherwise.
pub fn to_percent_byte(x: i32) -> Result<u8, String> {
    let byte = u8::try_from(x).map_err(|_| format!("{x} does not fit in a u8"))?;
    if byte > 100 {
        return Err(format!("{byte} is more than 100 percent"));
    }
    Ok(byte)
}

/// Compare floats with a tolerance instead of `==`.
pub fn close_enough(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() < tolerance
}

/// Exercise: the mean of the values, summed in u64 so it can't overflow.
pub fn average(values: &[u32]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let total: u64 = values.iter().map(|&v| u64::from(v)).sum();
    Some(total as f64 / values.len() as f64)
}

fn main() {
    println!("u8 range {}..={}", u8::MIN, u8::MAX);
    println!("i32 range {}..={}", i32::MIN, i32::MAX);

    let (checked, wrapped, saturated, overflowing) = add_sensor_readings(250, 10);
    println!("250 + 10 as u8: checked {checked:?}, wrapping {wrapped}, saturating {saturated}, overflowing {overflowing:?}");

    println!("300 as u8 = {}", 300_i32 as u8);
    println!("-1 as u32 = {}", -1_i32 as u32);
    println!("3.99 as i32 = {}", 3.99_f64 as i32);
    println!("to_percent_byte(300) = {:?}", to_percent_byte(300));
    println!("to_percent_byte(42) = {:?}", to_percent_byte(42));

    println!(
        "-7 / 2 = {}, -7 % 2 = {}, -7 rem_euclid 2 = {}",
        -7 / 2,
        -7 % 2,
        (-7_i32).rem_euclid(2)
    );
    println!("10 checked_div 0 = {:?}", 10_i32.checked_div(0));

    println!("0.1 + 0.2 == 0.3 ? {}", 0.1 + 0.2 == 0.3);
    println!("close_enough ? {}", close_enough(0.1 + 0.2, 0.3, 1e-9));
    let (nan, same_nan) = (f64::NAN, f64::NAN);
    println!(
        "1.0 / 0.0 = {}, NaN == NaN ? {}, is_nan {}",
        1.0 / 0.0,
        nan == same_nan,
        nan.is_nan()
    );
    println!("16_777_217 as f32 = {}", 16_777_217_i32 as f32);
    println!(
        "average of two u32::MAX = {:?}",
        average(&[u32::MAX, u32::MAX])
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overflow_styles() {
        assert_eq!(add_sensor_readings(250, 10), (None, 4, 255, (4, true)));
        assert_eq!(add_sensor_readings(1, 2), (Some(3), 3, 3, (3, false)));
    }

    #[test]
    fn safe_conversion() {
        assert_eq!(to_percent_byte(42), Ok(42));
        assert!(to_percent_byte(300).is_err());
        assert!(to_percent_byte(-1).is_err());
        assert!(to_percent_byte(150).is_err());
    }

    #[test]
    fn as_can_change_values() {
        assert_eq!(300_i32 as u8, 44);
        assert_eq!(-1_i32 as u32, u32::MAX);
        assert_eq!(1e20_f64 as i32, i32::MAX); // float to int saturates
        assert!(i8::MIN.checked_abs().is_none());
    }

    #[test]
    fn floats_need_tolerance() {
        let (a, b) = (0.1, 0.2);
        assert!(a + b != 0.3);
        assert!(close_enough(0.1 + 0.2, 0.3, 1e-9));
        assert!(f64::NAN.is_nan());
        assert_eq!(16_777_217_i32 as f32, 16_777_216.0);
    }

    #[test]
    fn average_does_not_overflow() {
        assert_eq!(average(&[]), None);
        assert_eq!(average(&[2, 4]), Some(3.0));
        assert_eq!(average(&[u32::MAX, u32::MAX]), Some(u32::MAX as f64));
    }
}
