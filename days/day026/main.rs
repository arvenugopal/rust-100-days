// Day 026: The ? Operator
// `?` after a Result says: if this is Err, return it from the current function now;
// if it's Ok, give me the value. It also converts the error with `From` when the
// function's error type is different. It works on Option the same way.

use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub enum ConfigError {
    MissingKey(String),
    BadNumber(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::MissingKey(k) => write!(f, "missing key: {k}"),
            ConfigError::BadNumber(v) => write!(f, "not a number: {v}"),
        }
    }
}

/// Lets `?` turn a ParseIntError into a ConfigError automatically.
impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        ConfigError::BadNumber(e.to_string())
    }
}

/// Find "key=value" in a block of text.
pub fn get<'a>(text: &'a str, key: &str) -> Result<&'a str, ConfigError> {
    text.lines()
        .filter_map(|l| l.split_once('='))
        .find(|(k, _)| k.trim() == key)
        .map(|(_, v)| v.trim())
        .ok_or_else(|| ConfigError::MissingKey(key.to_string()))
}

#[derive(Debug, PartialEq)]
pub struct Listener {
    pub host: String,
    pub port: u16,
    pub workers: u8,
}

/// Each `?` either unwraps the value or returns the error to the caller.
pub fn load_listener(text: &str) -> Result<Listener, ConfigError> {
    let host = get(text, "host")?.to_string();
    let port: u16 = get(text, "port")?.parse()?; // ParseIntError -> ConfigError via From
    let workers: u8 = get(text, "workers")?.parse()?;
    Ok(Listener {
        host,
        port,
        workers,
    })
}

/// `?` on Option inside a function that returns Option.
pub fn domain_of(fqdn: &str) -> Option<&str> {
    let (_, rest) = fqdn.split_once('.')?;
    Some(rest)
}

/// Exercise: total of comma-separated numbers; the first bad number fails the whole sum.
pub fn sum_csv(line: &str) -> Result<u64, ParseIntError> {
    let mut total = 0;
    for part in line.split(',') {
        total += part.trim().parse::<u64>()?;
    }
    Ok(total)
}

fn main() {
    let good = "host = 0.0.0.0\nport = 8443\nworkers = 4";
    println!("{:?}", load_listener(good));
    match load_listener("host = x\nport = eighty\nworkers = 1") {
        Ok(l) => println!("{l:?}"),
        Err(e) => println!("error: {e}"), // uses Display
    }
    println!("{:?}", load_listener("port = 1"));
    println!("{:?}", domain_of("core-01.dc1.example.com"));
    println!("{:?} {:?}", sum_csv("10, 20, 30"), sum_csv("10,x"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads() {
        let l = load_listener("host=a\nport=80\nworkers=2").unwrap();
        assert_eq!(l.port, 80);
        assert_eq!(l.workers, 2);
    }

    #[test]
    fn first_error_wins() {
        assert_eq!(
            load_listener("port=80"),
            Err(ConfigError::MissingKey("host".into()))
        );
        assert!(matches!(
            load_listener("host=a\nport=99999\nworkers=1"),
            Err(ConfigError::BadNumber(_))
        ));
        assert_eq!(
            ConfigError::MissingKey("x".into()).to_string(),
            "missing key: x"
        );
    }

    #[test]
    fn option_and_sum() {
        assert_eq!(domain_of("a.b.c"), Some("b.c"));
        assert_eq!(domain_of("localhost"), None);
        assert_eq!(sum_csv("1, 2,3"), Ok(6));
        assert!(sum_csv("1,,3").is_err());
    }
}
