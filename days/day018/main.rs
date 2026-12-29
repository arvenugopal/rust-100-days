// Day 018: Associated Functions
// Functions in an `impl` block that don't take `self` are associated functions,
// called with `Type::name()`. Constructors are the usual example: Rust has no
// special constructor syntax, `new` is just a convention.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Timeout {
    millis: u64, // private field: callers go through the constructors
}

impl Timeout {
    pub const DEFAULT: Timeout = Timeout { millis: 30_000 }; // associated constant

    pub fn from_millis(millis: u64) -> Self {
        Timeout { millis }
    }

    /// Exercise: build a Timeout from seconds and from minutes.
    pub fn from_secs(secs: u64) -> Self {
        Self::from_millis(secs * 1_000)
    }

    pub fn from_mins(mins: u64) -> Self {
        Self::from_secs(mins * 60)
    }

    pub fn as_millis(&self) -> u64 {
        self.millis
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reminder {
    pub title: String,
    pub every: Timeout,
    pub repeats: u32,
}

impl Reminder {
    /// The common constructor, with sensible defaults.
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            every: Timeout::from_mins(30),
            repeats: 3,
        }
    }

    /// A second, named constructor for an urgent reminder.
    pub fn urgent(title: &str) -> Self {
        Self {
            every: Timeout::from_mins(5),
            repeats: 10,
            ..Self::new(title)
        }
    }
}

fn main() {
    let t = Timeout::from_mins(2);
    println!("2 min = {} ms", t.as_millis());
    println!("default = {} ms", Timeout::DEFAULT.as_millis());

    let normal = Reminder::new("drink water");
    let urgent = Reminder::urgent("submit report");
    println!("{normal:?}");
    println!("{urgent:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeouts() {
        assert_eq!(Timeout::from_secs(3).as_millis(), 3_000);
        assert_eq!(Timeout::from_mins(1), Timeout::from_secs(60));
        assert_eq!(Timeout::DEFAULT.as_millis(), 30_000);
    }

    #[test]
    fn constructors() {
        let n = Reminder::new("t");
        assert_eq!(n.repeats, 3);
        let u = Reminder::urgent("t");
        assert_eq!(u.repeats, 10);
        assert_eq!(u.every, Timeout::from_mins(5));
        assert_eq!(u.title, "t");
    }
}
