// Day 060b (bonus): Macros with macro_rules!
// A macro matches the shape of the code you pass it and expands into normal
// Rust before type checking. Define a macro above the code that uses it.

use std::collections::HashMap;
use std::fmt;

/// One rule: paste the expression twice.
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

/// Exercise: the largest of one or more values, by recursion.
macro_rules! max_of {
    ($x:expr $(,)?) => {
        $x
    };
    ($first:expr, $($rest:expr),+ $(,)?) => {{
        let first = $first;
        let rest = max_of!($($rest),+);
        if first > rest { first } else { rest }
    }};
}

/// Build a HashMap<String, String> from `key => value` pairs.
macro_rules! string_map {
    ($($key:expr => $value:expr),* $(,)?) => {{
        // With zero pairs nothing is inserted, so `mut` would be unused there.
        #[allow(unused_mut)]
        let mut map = HashMap::new();
        $( map.insert($key.to_string(), $value.to_string()); )*
        map
    }};
}

/// Write a newtype and its Display impl for each (Name, "suffix") pair.
macro_rules! make_unit {
    ($($name:ident => $suffix:literal),* $(,)?) => {
        $(
            #[derive(Debug, Clone, Copy, PartialEq)]
            pub struct $name(pub f64);

            impl fmt::Display for $name {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    write!(f, "{}{}", self.0, $suffix)
                }
            }
        )*
    };
}

make_unit!(Metres => " m", Seconds => " s", Kilograms => " kg");

/// A tiny assertion that reports the source text of the failing check.
macro_rules! check {
    ($cond:expr) => {
        if $cond {
            Ok(())
        } else {
            Err(format!("check failed: {}", stringify!($cond)))
        }
    };
}

pub fn validate_age(age: i32) -> Result<(), String> {
    check!(age >= 0)?;
    check!(age < 150)?;
    Ok(())
}

fn main() {
    let a = 3;
    println!("square!(a + 1) = {}", square!(a + 1)); // (a + 1) * (a + 1) = 16
    println!("max_of!(3, 9, 4) = {}", max_of!(3, 9, 4));
    println!("max_of!(2.5, 1.0,) = {}", max_of!(2.5, 1.0,));

    let colours = string_map! { "sky" => "blue", "grass" => "green" };
    let mut keys: Vec<_> = colours.keys().collect();
    keys.sort();
    println!("string_map keys: {keys:?}");

    println!(
        "units: {}, {}, {}",
        Metres(12.5),
        Seconds(3.0),
        Kilograms(70.0)
    );
    println!("validate_age(30) = {:?}", validate_age(30));
    println!("validate_age(-2) = {:?}", validate_age(-2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square_keeps_expressions_grouped() {
        let a = 3;
        assert_eq!(square!(a + 1), 16);
        assert_eq!(square!(2.0), 4.0);
    }

    #[test]
    fn max_of_any_length() {
        assert_eq!(max_of!(7), 7);
        assert_eq!(max_of!(3, 9, 4), 9);
        assert_eq!(max_of!(-1, -5,), -1);
        assert_eq!(max_of!("pear", "apple"), "pear");
    }

    #[test]
    fn builds_maps() {
        let m = string_map! { "a" => 1, "b" => 2 };
        assert_eq!(m.len(), 2);
        assert_eq!(m["b"], "2");
        let empty: HashMap<String, String> = string_map! {};
        assert!(empty.is_empty());
    }

    #[test]
    fn generated_units_display() {
        assert_eq!(Metres(2.0).to_string(), "2 m");
        assert_eq!(Kilograms(1.5).to_string(), "1.5 kg");
    }

    #[test]
    fn check_reports_source_text() {
        assert_eq!(validate_age(40), Ok(()));
        assert_eq!(
            validate_age(200),
            Err("check failed: age < 150".to_string())
        );
    }
}
