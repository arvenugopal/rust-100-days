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
pub struct HealthCheck {
    pub target: String,
    pub interval: Timeout,
    pub retries: u32,
}

impl HealthCheck {
    /// The common constructor, with sensible defaults.
    pub fn new(target: &str) -> Self {
        Self {
            target: target.to_string(),
            interval: Timeout::from_secs(10),
            retries: 3,
        }
    }

    /// A second, named constructor for a stricter profile.
    pub fn aggressive(target: &str) -> Self {
        Self {
            interval: Timeout::from_secs(2),
            retries: 1,
            ..Self::new(target)
        }
    }
}

fn main() {
    let t = Timeout::from_mins(2);
    println!("2 min = {} ms", t.as_millis());
    println!("default = {} ms", Timeout::DEFAULT.as_millis());

    let normal = HealthCheck::new("https://api.internal/health");
    let fast = HealthCheck::aggressive("https://pay.internal/health");
    println!("{normal:?}");
    println!("{fast:?}");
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
        let n = HealthCheck::new("t");
        assert_eq!(n.retries, 3);
        let a = HealthCheck::aggressive("t");
        assert_eq!(a.retries, 1);
        assert_eq!(a.interval, Timeout::from_secs(2));
        assert_eq!(a.target, "t");
    }
}
