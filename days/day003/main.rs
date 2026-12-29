// Day 003: Shadowing & Constants
// `const` is a compile-time value with an explicit type, written in UPPER_SNAKE_CASE.
// Shadowing re-declares a name with `let`; the new binding can even have a new type.

pub const DEFAULT_QUANTITY: u32 = 1;
pub const MAX_QUANTITY: u32 = 100;

/// Parse a quantity from text like " 12 ". Falls back to DEFAULT_QUANTITY on bad
/// input and caps the value at MAX_QUANTITY.
pub fn parse_quantity(raw: &str) -> u32 {
    let qty = raw.trim(); // &str
    let qty: u32 = qty.parse().unwrap_or(DEFAULT_QUANTITY); // shadowed: now u32
    qty.min(MAX_QUANTITY) // the last expression is the return value
}

/// Exercise: turn a display name into a username with shadowing:
/// trim, lowercase, spaces to underscores.
pub fn username(raw: &str) -> String {
    let name = raw.trim();
    let name = name.to_lowercase();
    name.replace(' ', "_")
}

fn main() {
    println!("default {DEFAULT_QUANTITY}, max {MAX_QUANTITY}");
    println!("parse_quantity(\" 12 \") = {}", parse_quantity(" 12 "));
    println!("parse_quantity(\"abc\") = {}", parse_quantity("abc"));
    println!("{}", username("  Asha Rao "));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_caps() {
        assert_eq!(parse_quantity(" 12 "), 12);
        assert_eq!(parse_quantity("500"), MAX_QUANTITY);
        assert_eq!(parse_quantity("not a number"), DEFAULT_QUANTITY);
    }

    #[test]
    fn usernames() {
        assert_eq!(username("  Asha Rao "), "asha_rao");
        assert_eq!(username("ravi"), "ravi");
    }
}
