// Day 023: Modules & Visibility
// `mod` groups code into namespaces. Everything is private to its module unless
// marked `pub`. A struct can be public while its fields stay private, so callers
// must go through functions that keep it valid.

pub mod shop {
    /// Public struct, private field: only `Price::parse` can build one.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Price {
        cents: u64,
    }

    impl Price {
        /// "12.50" -> 1250 cents. At most two decimal places; no negatives.
        pub fn parse(s: &str) -> Option<Price> {
            let (whole, frac) = s.trim().split_once('.').unwrap_or((s.trim(), "0"));
            if frac.len() > 2 {
                return None;
            }
            let whole: u64 = whole.parse().ok()?;
            let frac: u64 = format!("{frac:0<2}").parse().ok()?;
            Some(Price {
                cents: whole * 100 + frac,
            })
        }

        pub fn with_tax(&self) -> Price {
            Price {
                cents: helpers::add_percent(self.cents, 18),
            }
        }

        pub fn cents(&self) -> u64 {
            self.cents
        }
    }

    /// Private module: invisible outside `shop`.
    mod helpers {
        pub fn add_percent(cents: u64, percent: u64) -> u64 {
            cents + (cents * percent).div_ceil(100)
        }
    }

    pub mod names {
        /// pub(crate): usable anywhere in this crate, not by outside users of a library.
        pub(crate) fn is_valid_word(word: &str) -> bool {
            !word.is_empty()
                && word.len() <= 20
                && word
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        }

        /// Exercise: a product code like "tea-green-500" is valid when every dash-separated
        /// word is valid and there are at most 5 words.
        pub fn is_valid_code(code: &str) -> bool {
            let words: Vec<&str> = code.split('-').collect();
            words.len() <= 5 && words.iter().all(|w| is_valid_word(w))
        }
    }
}

fn main() {
    let p = shop::Price::parse("12.5").expect("valid price");
    println!("{} cents, with tax {}", p.cents(), p.with_tax().cents());
    // let bad = shop::Price { cents: 5 }; // error: field `cents` is private
    // shop::helpers::add_percent(100, 5); // error: module `helpers` is private
    for c in ["tea-green-500", "Tea-green", "a--b"] {
        println!("{c}: {}", shop::names::is_valid_code(c));
    }
}

#[cfg(test)]
mod tests {
    use super::shop::{names, Price};

    #[test]
    fn parses_prices() {
        assert_eq!(Price::parse("12.50").unwrap().cents(), 1250);
        assert_eq!(Price::parse("12.5").unwrap().cents(), 1250);
        assert_eq!(Price::parse("7").unwrap().cents(), 700);
        assert_eq!(Price::parse("1.999"), None);
        assert_eq!(Price::parse("-3"), None);
        assert_eq!(Price::parse("abc"), None);
        assert_eq!(Price::parse("100").unwrap().with_tax().cents(), 11_800);
    }

    #[test]
    fn codes() {
        assert!(names::is_valid_code("tea-green-500"));
        assert!(!names::is_valid_code("Tea-green"));
        assert!(!names::is_valid_code("a--b"));
        assert!(!names::is_valid_code("a-b-c-d-e-f"));
    }
}
