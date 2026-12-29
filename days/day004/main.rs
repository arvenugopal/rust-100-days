// Day 004: Scalar Types
// Integers (i8..i128, u8..u128, isize/usize), floats (f32, f64), bool and char.
// Integer overflow panics in debug builds and wraps in release, so say what you want:
// checked_*, wrapping_* or saturating_*.

/// Decrement an IP TTL. A packet whose TTL would reach zero is dropped (None).
pub fn decrement_ttl(ttl: u8) -> Option<u8> {
    match ttl.checked_sub(1) {
        Some(0) | None => None,
        Some(t) => Some(t),
    }
}

/// Exercise: link speed in megabits per second to bytes per second.
/// 1 Mbps = 1_000_000 bits; 8 bits per byte. Use u64 so 400G links fit.
pub fn mbps_to_bytes_per_sec(mbps: u64) -> u64 {
    mbps * 1_000_000 / 8
}

/// Percentage as f64, for reports.
pub fn utilisation_percent(used: u64, capacity: u64) -> f64 {
    if capacity == 0 {
        return 0.0;
    }
    used as f64 / capacity as f64 * 100.0
}

fn main() {
    let small: u8 = 255;
    println!("u8 max {small}, wrapping +1 = {}", small.wrapping_add(1));
    println!("saturating +1 = {}", small.saturating_add(1));
    println!("checked +1 = {:?}", small.checked_add(1));

    let up: bool = true;
    let flag: char = '✓'; // char is a Unicode scalar value, 4 bytes
    println!("link up: {up} {flag}");

    println!(
        "TTL 64 -> {:?}, TTL 1 -> {:?}",
        decrement_ttl(64),
        decrement_ttl(1)
    );
    println!("10G = {} bytes/s", mbps_to_bytes_per_sec(10_000));
    println!("utilisation {:.1}%", utilisation_percent(7_500, 10_000));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ttl_rules() {
        assert_eq!(decrement_ttl(64), Some(63));
        assert_eq!(decrement_ttl(1), None);
        assert_eq!(decrement_ttl(0), None);
    }

    #[test]
    fn speed_conversion() {
        assert_eq!(mbps_to_bytes_per_sec(8), 1_000_000);
        assert_eq!(mbps_to_bytes_per_sec(400_000), 50_000_000_000);
    }

    #[test]
    fn utilisation() {
        assert!((utilisation_percent(1, 4) - 25.0).abs() < f64::EPSILON);
        assert_eq!(utilisation_percent(5, 0), 0.0);
    }
}
