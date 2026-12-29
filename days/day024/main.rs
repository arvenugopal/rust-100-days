// Day 024: Paths & use
// A path names an item: `std::collections::HashMap`, `crate::config::load`,
// `super::helper`. `use` brings a path into scope so you can write the short name.

use std::collections::{BTreeMap, HashMap}; // nested import
use std::fmt::Write as _; // import a trait only for its methods
use std::io::Result as IoResult; // rename with `as`

pub mod config {
    pub const DEFAULT_PORT: u16 = 8080;

    pub mod parse {
        // super:: goes up one module; crate:: starts at the crate root.
        use super::DEFAULT_PORT;

        pub fn port(text: &str) -> u16 {
            text.trim().parse().unwrap_or(DEFAULT_PORT)
        }

        pub fn port_via_crate_path(text: &str) -> u16 {
            text.trim().parse().unwrap_or(crate::config::DEFAULT_PORT)
        }
    }

    // Re-export: callers can write config::port instead of config::parse::port.
    pub use parse::port;
}

use config::port; // the re-exported name

/// Count services per team, sorted by team name (BTreeMap keeps keys ordered).
pub fn services_by_team(pairs: &[(&str, &str)]) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for (team, _svc) in pairs {
        *m.entry(team.to_string()).or_insert(0) += 1;
    }
    m
}

/// Exercise: render a HashMap of settings as sorted "key=value" lines using `write!`.
pub fn render(settings: &HashMap<&str, String>) -> String {
    let mut keys: Vec<&&str> = settings.keys().collect();
    keys.sort();
    let mut out = String::new();
    for k in keys {
        let _ = writeln!(out, "{k}={}", settings[*k]);
    }
    out
}

pub fn not_really_io() -> IoResult<u16> {
    Ok(port("9000"))
}

fn main() {
    println!("port {}", port("8443"));
    println!("default {}", config::parse::port("oops"));
    println!("same {}", config::parse::port_via_crate_path(""));
    println!(
        "{:?}",
        services_by_team(&[("net", "dns"), ("app", "api"), ("net", "dhcp")])
    );
    let mut s = HashMap::new();
    s.insert("mtu", "9000".to_string());
    s.insert("asn", "65001".to_string());
    print!("{}", render(&s));
    println!("{:?}", not_really_io());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_reach_the_same_item() {
        assert_eq!(port("1234"), 1234);
        assert_eq!(config::parse::port("x"), config::DEFAULT_PORT);
        assert_eq!(config::parse::port_via_crate_path("x"), 8080);
    }

    #[test]
    fn counts_sorted() {
        let m = services_by_team(&[("net", "a"), ("app", "b"), ("net", "c")]);
        let keys: Vec<&String> = m.keys().collect();
        assert_eq!(keys, ["app", "net"]);
        assert_eq!(m["net"], 2);
    }

    #[test]
    fn renders_sorted() {
        let mut s = HashMap::new();
        s.insert("b", "2".to_string());
        s.insert("a", "1".to_string());
        assert_eq!(render(&s), "a=1\nb=2\n");
    }
}
