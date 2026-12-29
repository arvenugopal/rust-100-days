// Day 016: Tuple Structs & Unit Structs
// A tuple struct is a named tuple: `struct UserId(u32);`. Wrapping a plain number
// in its own type stops you mixing up values that share a representation.
// A unit struct has no fields at all and is used as a marker.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UserId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrderId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Celsius(pub f64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fahrenheit(pub f64);

/// Unit struct: a marker with no data.
#[derive(Debug)]
pub struct DryRun;

/// Takes a UserId, so passing an OrderId by mistake is a compile error.
pub fn user_label(id: UserId) -> String {
    format!("user #{}", id.0)
}

pub fn order_label(id: OrderId) -> String {
    format!("order #{:06}", id.0)
}

/// Exercise: convert between the two temperature types.
pub fn to_fahrenheit(c: Celsius) -> Fahrenheit {
    Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
}

pub fn to_celsius(f: Fahrenheit) -> Celsius {
    Celsius((f.0 - 32.0) * 5.0 / 9.0)
}

pub fn delete_file(path: &str, _mode: DryRun) -> String {
    format!("would delete {path}")
}

fn main() {
    let user = UserId(42);
    let order = OrderId(42);
    println!("{} / {}", user_label(user), order_label(order));
    // user_label(order); // error[E0308]: expected `UserId`, found `OrderId`

    let UserId(raw) = user; // destructure to get the inner value
    println!("raw id {raw}");

    let today = Celsius(31.0);
    println!("{today:?} = {:?}", to_fahrenheit(today));
    println!("{}", delete_file("old.log", DryRun));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_keep_their_meaning() {
        assert_eq!(user_label(UserId(7)), "user #7");
        assert_eq!(order_label(OrderId(7)), "order #000007");
    }

    #[test]
    fn temperatures_round_trip() {
        assert_eq!(to_fahrenheit(Celsius(100.0)), Fahrenheit(212.0));
        assert_eq!(to_celsius(Fahrenheit(32.0)), Celsius(0.0));
        let back = to_celsius(to_fahrenheit(Celsius(27.0)));
        assert!((back.0 - 27.0).abs() < 1e-9);
    }

    #[test]
    fn dry_run_marker() {
        assert_eq!(delete_file("x", DryRun), "would delete x");
    }
}
