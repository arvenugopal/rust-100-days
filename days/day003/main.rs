// Day 003: Shadowing & Constants
// `const` is a compile-time value with an explicit type, written in UPPER_SNAKE_CASE.
// Shadowing re-declares a name with `let`; the new binding can even have a new type.

pub const DEFAULT_MTU: u32 = 1500;
pub const JUMBO_MTU: u32 = 9000;

/// Parse an MTU from text like " 9000 ". Falls back to DEFAULT_MTU on bad input
/// and caps the value at JUMBO_MTU.
pub fn parse_mtu(raw: &str) -> u32 {
    let mtu = raw.trim(); // &str
    let mtu: u32 = mtu.parse().unwrap_or(DEFAULT_MTU); // shadowed: now u32
    mtu.min(JUMBO_MTU) // the last expression is the return value
}

/// Exercise: normalise a hostname with shadowing: trim, lowercase, drop a trailing dot.
pub fn normalise_hostname(raw: &str) -> String {
    let name = raw.trim();
    let name = name.to_lowercase();
    name.trim_end_matches('.').to_string()
}

fn main() {
    println!("default MTU {DEFAULT_MTU}, jumbo {JUMBO_MTU}");
    println!("parse_mtu(\" 9000 \") = {}", parse_mtu(" 9000 "));
    println!("parse_mtu(\"abc\") = {}", parse_mtu("abc"));
    println!("{}", normalise_hostname("  Core-SW01.Example.COM. "));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_caps_mtu() {
        assert_eq!(parse_mtu(" 9000 "), 9000);
        assert_eq!(parse_mtu("65000"), JUMBO_MTU);
        assert_eq!(parse_mtu("not a number"), DEFAULT_MTU);
    }

    #[test]
    fn normalises_hostnames() {
        assert_eq!(
            normalise_hostname("  Core-SW01.Example.COM. "),
            "core-sw01.example.com"
        );
        assert_eq!(normalise_hostname("router"), "router");
    }
}
