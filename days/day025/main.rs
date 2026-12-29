// Day 025: Result<T, E>
// Result<T, E> is Ok(value) or Err(error). Use it for anything that can fail for
// reasons outside your control: bad input, a missing file, a refused request.

#[derive(Debug, PartialEq)]
pub enum DateError {
    WrongShape,
    NotANumber(String),
    OutOfRange(String),
}

/// Parse "2026-12-29" into (year, month, day). Checks month 1-12 and day 1-31.
pub fn parse_date(s: &str) -> Result<(u32, u32, u32), DateError> {
    let parts: Vec<&str> = s.trim().split('-').collect();
    if parts.len() != 3 {
        return Err(DateError::WrongShape);
    }
    let mut nums = [0u32; 3];
    for (i, p) in parts.iter().enumerate() {
        nums[i] = match p.parse() {
            Ok(v) => v,
            Err(_) => return Err(DateError::NotANumber(p.to_string())),
        };
    }
    let [year, month, day] = nums;
    if !(1..=12).contains(&month) {
        return Err(DateError::OutOfRange(format!("month {month}")));
    }
    if !(1..=31).contains(&day) {
        return Err(DateError::OutOfRange(format!("day {day}")));
    }
    Ok((year, month, day))
}

/// Results compose with combinators too.
pub fn year_or_zero(s: &str) -> u32 {
    parse_date(s).map(|(y, _, _)| y).unwrap_or(0)
}

/// Exercise: split a list into the dates that parsed and the error messages for the rest.
pub fn partition_dates(list: &[&str]) -> (Vec<(u32, u32, u32)>, Vec<String>) {
    let mut good = Vec::new();
    let mut bad = Vec::new();
    for s in list {
        match parse_date(s) {
            Ok(d) => good.push(d),
            Err(e) => bad.push(format!("{s}: {e:?}")),
        }
    }
    (good, bad)
}

fn main() {
    for s in ["2026-12-29", "29/12/2026", "2026-Dec-29", "2026-13-01"] {
        match parse_date(s) {
            Ok((y, m, d)) => println!("{s}: year {y}, month {m}, day {d}"),
            Err(e) => println!("{s}: error {e:?}"),
        }
    }
    println!("year {}", year_or_zero("1976-04-28"));
    let (good, bad) = partition_dates(&["2026-01-01", "nope", "2025-06-15"]);
    println!("{} good, bad: {bad:?}", good.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_good_date() {
        assert_eq!(parse_date("2026-12-29"), Ok((2026, 12, 29)));
    }

    #[test]
    fn reports_each_error() {
        assert_eq!(parse_date("29/12/2026"), Err(DateError::WrongShape));
        assert_eq!(
            parse_date("2026-Dec-29"),
            Err(DateError::NotANumber("Dec".into()))
        );
        assert_eq!(
            parse_date("2026-13-01"),
            Err(DateError::OutOfRange("month 13".into()))
        );
        assert!(matches!(
            parse_date("2026-01-40"),
            Err(DateError::OutOfRange(_))
        ));
    }

    #[test]
    fn partitions() {
        let (g, b) = partition_dates(&["2026-01-01", "x", "2025-06-15"]);
        assert_eq!(g.len(), 2);
        assert_eq!(b, vec!["x: WrongShape"]);
        assert_eq!(year_or_zero("bad"), 0);
    }
}
