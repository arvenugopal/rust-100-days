// Day 021: Option<T> & Some/None
// Option<T> is how Rust says "maybe there's a value". There is no null: if a
// function can come back empty, its return type says so and the caller must deal with it.

use std::collections::HashMap;

/// Look up a device's management IP. Missing devices give None.
pub fn mgmt_ip<'a>(inventory: &'a HashMap<&str, &str>, host: &str) -> Option<&'a str> {
    inventory.get(host).copied()
}

/// Parse "vlan 100" style config lines. Anything else is None.
pub fn parse_vlan(line: &str) -> Option<u16> {
    let rest = line.trim().strip_prefix("vlan ")?; // ? on Option returns None early
    let id: u16 = rest.trim().parse().ok()?; // .ok() turns Result into Option
    if (1..=4094).contains(&id) {
        Some(id)
    } else {
        None
    }
}

/// Combinators instead of match: map, and_then, filter, unwrap_or.
pub fn port_or_default(text: Option<&str>) -> u16 {
    text.and_then(|t| t.parse::<u16>().ok())
        .filter(|&p| p != 0)
        .unwrap_or(443)
}

/// Exercise: the first VLAN in a config, plus how many VLAN lines were valid.
pub fn first_and_count(config: &str) -> (Option<u16>, usize) {
    let vlans: Vec<u16> = config.lines().filter_map(parse_vlan).collect();
    (vlans.first().copied(), vlans.len())
}

fn main() {
    let mut inv = HashMap::new();
    inv.insert("core-01", "10.0.0.1");
    match mgmt_ip(&inv, "core-01") {
        Some(ip) => println!("core-01 at {ip}"),
        None => println!("core-01 not found"),
    }
    println!("edge-09 -> {:?}", mgmt_ip(&inv, "edge-09"));

    for line in ["vlan 100", "vlan 5000", "interface eth0", "vlan abc"] {
        println!("{line:?} -> {:?}", parse_vlan(line));
    }
    println!("port {}", port_or_default(Some("8443")));
    println!("port {}", port_or_default(None));
    println!(
        "{:?}",
        first_and_count("vlan 10\nhostname x\nvlan 20\nvlan 9999")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookups() {
        let mut inv = HashMap::new();
        inv.insert("a", "10.0.0.1");
        assert_eq!(mgmt_ip(&inv, "a"), Some("10.0.0.1"));
        assert_eq!(mgmt_ip(&inv, "b"), None);
    }

    #[test]
    fn vlan_lines() {
        assert_eq!(parse_vlan("vlan 100"), Some(100));
        assert_eq!(parse_vlan("  vlan 4094 "), Some(4094));
        assert_eq!(parse_vlan("vlan 0"), None);
        assert_eq!(parse_vlan("vlan x"), None);
        assert_eq!(parse_vlan("interface eth0"), None);
    }

    #[test]
    fn combinators() {
        assert_eq!(port_or_default(Some("8443")), 8443);
        assert_eq!(port_or_default(Some("0")), 443);
        assert_eq!(port_or_default(Some("http")), 443);
        assert_eq!(port_or_default(None), 443);
    }

    #[test]
    fn first_and_count_works() {
        assert_eq!(first_and_count("vlan 10\nx\nvlan 20"), (Some(10), 2));
        assert_eq!(first_and_count("nothing here"), (None, 0));
    }
}
