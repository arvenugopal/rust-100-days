// Day 027: Custom Error Enums
// One enum lists every way an operation can fail, each variant carrying the details.
// Implement Display for people, std::error::Error so it fits the ecosystem, and From
// for each lower-level error so `?` converts automatically.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
pub enum OrderError {
    BadQuantity(ParseIntError),
    OutOfStock { requested: u32, available: u32 },
    UnknownItem(String),
}

impl fmt::Display for OrderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderError::BadQuantity(e) => write!(f, "quantity is not a number ({e})"),
            OrderError::OutOfStock {
                requested,
                available,
            } => {
                write!(f, "asked for {requested}, only {available} in stock")
            }
            OrderError::UnknownItem(i) => write!(f, "no item called {i}"),
        }
    }
}

impl Error for OrderError {
    /// The underlying cause, if there is one.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            OrderError::BadQuantity(e) => Some(e),
            _ => None,
        }
    }
}

impl From<ParseIntError> for OrderError {
    fn from(e: ParseIntError) -> Self {
        OrderError::BadQuantity(e)
    }
}

pub const MENU: &[&str] = &["tea", "coffee", "biscuit"];

/// Check an order against the menu and the stock level.
pub fn place(item: &str, quantity: &str, stock: u32) -> Result<String, OrderError> {
    if !MENU.contains(&item) {
        return Err(OrderError::UnknownItem(item.to_string()));
    }
    let n: u32 = quantity.trim().parse()?;
    if n > stock {
        return Err(OrderError::OutOfStock {
            requested: n,
            available: stock,
        });
    }
    Ok(format!("{n} x {item}"))
}

/// Exercise: say whether an error is worth retrying. Only stock problems might clear later.
pub fn is_retryable(e: &OrderError) -> bool {
    matches!(e, OrderError::OutOfStock { .. })
}

/// Box<dyn Error> accepts any error type: handy in main and quick tools.
pub fn run(item: &str, quantity: &str) -> Result<String, Box<dyn Error>> {
    let order = place(item, quantity, 10)?;
    Ok(order)
}

fn main() {
    for (item, qty) in [
        ("tea", "3"),
        ("pizza", "1"),
        ("coffee", "50"),
        ("biscuit", "two"),
    ] {
        match place(item, qty, 10) {
            Ok(o) => println!("ok: {o}"),
            Err(e) => {
                println!("error: {e} (retry: {})", is_retryable(&e));
                if let Some(cause) = e.source() {
                    println!("  caused by: {cause}");
                }
            }
        }
    }
    println!("{:?}", run("tea", "2").map_err(|e| e.to_string()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path() {
        assert_eq!(place("tea", "2", 10).unwrap(), "2 x tea");
    }

    #[test]
    fn each_error() {
        assert!(matches!(
            place("pizza", "1", 10),
            Err(OrderError::UnknownItem(_))
        ));
        let e = place("tea", "11", 10).unwrap_err();
        assert_eq!(e.to_string(), "asked for 11, only 10 in stock");
        assert!(is_retryable(&e));
        let e = place("tea", "x", 10).unwrap_err();
        assert!(e.source().is_some());
        assert!(!is_retryable(&e));
    }

    #[test]
    fn boxed() {
        assert!(run("nothing", "1").is_err());
    }
}
