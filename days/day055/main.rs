// Day 055: Environment variables
// Read env vars once into a typed Config. Taking a lookup function instead of
// calling env::var directly makes the loader easy to test.
use std::env;

#[derive(Debug, PartialEq)]
pub struct Config {
    pub app_name: String,
    pub workers: u16,
    pub debug: bool,
    pub api_key: Option<String>,
    pub region: String, // exercise
}

pub fn parse_bool(name: &str, v: &str) -> Result<bool, String> {
    match v.trim().to_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Ok(true),
        "0" | "false" | "no" | "off" => Ok(false),
        _ => Err(format!("{name} must be true or false, got {v:?}")),
    }
}

pub fn load_config<F>(lookup: F) -> Result<Config, String>
where
    F: Fn(&str) -> Option<String>,
{
    let app_name = lookup("APP_NAME").unwrap_or_else(|| "demo".to_string());
    let workers = match lookup("APP_WORKERS") {
        None => 4,
        Some(v) => match v.trim().parse::<u16>() {
            Ok(n) if n > 0 => n,
            _ => {
                return Err(format!(
                    "APP_WORKERS must be a number from 1 to 65535, got {v:?}"
                ))
            }
        },
    };
    let debug = match lookup("APP_DEBUG") {
        None => false,
        Some(v) => parse_bool("APP_DEBUG", &v)?,
    };
    let api_key = lookup("APP_API_KEY").filter(|k| !k.trim().is_empty());
    let region = lookup("APP_REGION").ok_or("APP_REGION is required (in, sg or my)")?;
    if !["in", "sg", "my"].contains(&region.as_str()) {
        return Err(format!("APP_REGION must be in, sg or my, got {region:?}"));
    }
    Ok(Config {
        app_name,
        workers,
        debug,
        api_key,
        region,
    })
}

/// Safe to print: the key's value is never shown.
pub fn describe(c: &Config) -> String {
    let key = if c.api_key.is_some() {
        "set"
    } else {
        "not set"
    };
    format!(
        "{} in {}: {} workers, debug {}, api key {key}",
        c.app_name, c.region, c.workers, c.debug
    )
}

fn main() {
    // For the demo, fall back to region "in" when APP_REGION isn't set.
    let real = |name: &str| match env::var(name) {
        Ok(v) => Some(v),
        Err(_) if name == "APP_REGION" => Some("in".to_string()),
        Err(_) => None,
    };
    match load_config(real) {
        Ok(c) => println!("{}", describe(&c)),
        Err(e) => {
            eprintln!("config error: {e}");
            std::process::exit(1);
        }
    }
    let count = env::vars().count();
    println!("this process sees {count} environment variables");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn from(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |k| map.get(k).cloned()
    }

    #[test]
    fn defaults_when_only_region_set() {
        let c = load_config(from(&[("APP_REGION", "sg")])).unwrap();
        assert_eq!(
            (c.app_name.as_str(), c.workers, c.debug, c.api_key),
            ("demo", 4, false, None)
        );
    }

    #[test]
    fn values_are_parsed() {
        let c = load_config(from(&[
            ("APP_NAME", "shop"),
            ("APP_WORKERS", "16"),
            ("APP_DEBUG", "Yes"),
            ("APP_API_KEY", "abc123"),
            ("APP_REGION", "my"),
        ]))
        .unwrap();
        assert_eq!(c.workers, 16);
        assert!(c.debug);
        assert_eq!(
            describe(&c),
            "shop in my: 16 workers, debug true, api key set"
        );
        assert!(!describe(&c).contains("abc123"));
    }

    #[test]
    fn bad_values_name_the_variable() {
        let e = load_config(from(&[("APP_WORKERS", "0"), ("APP_REGION", "in")])).unwrap_err();
        assert!(e.starts_with("APP_WORKERS"));
        let e = load_config(from(&[("APP_DEBUG", "maybe"), ("APP_REGION", "in")])).unwrap_err();
        assert!(e.starts_with("APP_DEBUG"));
    }

    #[test]
    fn region_is_required_and_checked() {
        assert!(load_config(from(&[])).unwrap_err().contains("required"));
        assert!(load_config(from(&[("APP_REGION", "uk")]))
            .unwrap_err()
            .contains("\"uk\""));
    }
}
