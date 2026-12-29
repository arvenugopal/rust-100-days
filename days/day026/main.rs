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
pub struct Profile {
    pub name: String,
    pub age: u8,
    pub score: u32,
}

/// Each `?` either unwraps the value or returns the error to the caller.
pub fn load_profile(text: &str) -> Result<Profile, ConfigError> {
    let name = get(text, "name")?.to_string();
    let age: u8 = get(text, "age")?.parse()?; // ParseIntError -> ConfigError via From
    let score: u32 = get(text, "score")?.parse()?;
    Ok(Profile { name, age, score })
}

/// `?` on Option inside a function that returns Option.
pub fn extension_of(file: &str) -> Option<&str> {
    let (_, ext) = file.rsplit_once('.')?;
    Some(ext)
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
    let good = "name = Asha\nage = 29\nscore = 88";
    println!("{:?}", load_profile(good));
    match load_profile("name = x\nage = old\nscore = 1") {
        Ok(p) => println!("{p:?}"),
        Err(e) => println!("error: {e}"), // uses Display
    }
    println!("{:?}", load_profile("age = 1"));
    println!("{:?}", extension_of("report.final.pdf"));
    println!("{:?} {:?}", sum_csv("10, 20, 30"), sum_csv("10,x"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads() {
        let p = load_profile("name=a\nage=30\nscore=2").unwrap();
        assert_eq!(p.age, 30);
        assert_eq!(p.score, 2);
    }

    #[test]
    fn first_error_wins() {
        assert_eq!(
            load_profile("age=30"),
            Err(ConfigError::MissingKey("name".into()))
        );
        assert!(matches!(
            load_profile("name=a\nage=300\nscore=1"),
            Err(ConfigError::BadNumber(_))
        ));
        assert_eq!(
            ConfigError::MissingKey("x".into()).to_string(),
            "missing key: x"
        );
    }

    #[test]
    fn option_and_sum() {
        assert_eq!(extension_of("a.tar.gz"), Some("gz"));
        assert_eq!(extension_of("README"), None);
        assert_eq!(sum_csv("1, 2,3"), Ok(6));
        assert!(sum_csv("1,,3").is_err());
    }
}
