// Day 060: Newtype pattern
// A one-field tuple struct is free at run time but a different type at compile
// time: values can't be mixed up, and a checking constructor keeps them valid.
use std::fmt;
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UserId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OrderId(pub u32);

pub struct OrderRecord {
    pub id: OrderId,
    pub owner: UserId,
}

/// Swapping the two arguments is a compile error, not a quiet bug.
pub fn find_order(orders: &[OrderRecord], owner: UserId, id: OrderId) -> bool {
    orders.iter().any(|o| o.owner == owner && o.id == id)
}

/// Always holds a checked, lowercase address. The field is private.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    pub fn parse(text: &str) -> Result<Email, String> {
        let t = text.trim().to_lowercase();
        match t.split_once('@') {
            Some((user, domain))
                if !user.is_empty() && domain.contains('.') && !domain.starts_with('.') =>
            {
                Ok(Email(t))
            }
            _ => Err(format!("not a valid email: {text:?}")),
        }
    }
    pub fn domain(&self) -> &str {
        self.0.split_once('@').map(|(_, d)| d).unwrap_or("")
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money(u64); // cents, never negative

impl Money {
    pub fn from_cents(cents: i64) -> Result<Money, String> {
        u64::try_from(cents)
            .map(Money)
            .map_err(|_| format!("money can't be negative: {cents}"))
    }
}

impl Add for Money {
    type Output = Money;
    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "₹{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

/// A newtype lets us implement Display for what is really a Vec<String>.
pub struct Tags(pub Vec<String>);

impl fmt::Display for Tags {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "#{}", self.0.join(" #"))
    }
}

/// Exercise: units that can't be mixed by accident.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meters(pub f64);
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Feet(pub f64);

impl From<Feet> for Meters {
    fn from(f: Feet) -> Meters {
        Meters(f.0 * 0.3048)
    }
}

impl Add for Meters {
    type Output = Meters;
    fn add(self, other: Meters) -> Meters {
        Meters(self.0 + other.0)
    }
}

fn main() {
    let orders = vec![OrderRecord {
        id: OrderId(500),
        owner: UserId(7),
    }];
    println!("found: {}", find_order(&orders, UserId(7), OrderId(500)));
    // find_order(&orders, OrderId(500), UserId(7)); // compile error: types swapped

    match Email::parse("  Asha@Example.COM ") {
        Ok(e) => println!("email {} at {}", e.as_str(), e.domain()),
        Err(e) => println!("{e}"),
    }
    println!("{:?}", Email::parse("asha@"));

    let total = Money::from_cents(1250).unwrap() + Money::from_cents(99).unwrap();
    println!("total {total}");
    println!("{:?}", Money::from_cents(-5));

    println!("{}", Tags(vec!["rust".into(), "newtype".into()]));
    let run = Meters(1.0) + Feet(10.0).into();
    println!("{:.3} m", run.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_distinct_types() {
        let orders = vec![OrderRecord {
            id: OrderId(1),
            owner: UserId(2),
        }];
        assert!(find_order(&orders, UserId(2), OrderId(1)));
        assert!(!find_order(&orders, UserId(1), OrderId(2)));
        assert_eq!(std::mem::size_of::<UserId>(), std::mem::size_of::<u32>());
    }

    #[test]
    fn email_is_checked_once() {
        let e = Email::parse("Ravi@Mail.in").unwrap();
        assert_eq!((e.as_str(), e.domain()), ("ravi@mail.in", "mail.in"));
        for bad in ["", "ravi", "@mail.in", "ravi@mail", "ravi@.in"] {
            assert!(Email::parse(bad).is_err(), "{bad:?} should fail");
        }
    }

    #[test]
    fn money_adds_and_prints() {
        let m = Money::from_cents(5).unwrap() + Money::from_cents(1000).unwrap();
        assert_eq!(m.to_string(), "₹10.05");
        assert!(Money::from_cents(-1).is_err());
        assert!(Money::from_cents(1).unwrap() < Money::from_cents(2).unwrap());
    }

    #[test]
    fn tags_display() {
        assert_eq!(Tags(vec!["a".into(), "b".into()]).to_string(), "#a #b");
    }

    #[test]
    fn meters_and_feet() {
        let total = Meters(1.0) + Feet(10.0).into();
        assert!((total.0 - 4.048).abs() < 1e-9);
    }
}
