// Day 030: HashMap<K, V>
// A HashMap stores values by key with fast lookup. Keys must implement Eq + Hash.
// The entry API inserts or updates in one step. Iteration order is not defined;
// use BTreeMap when you need keys sorted.

use std::collections::HashMap;

/// Count log lines per level ("ERROR", "WARN", ...), using the first word of each line.
pub fn count_levels(log: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for line in log.lines() {
        if let Some(level) = line.split_whitespace().next() {
            *counts.entry(level.to_string()).or_insert(0) += 1;
        }
    }
    counts
}

/// Group hosts by site: "sg-web-01" goes under "sg".
pub fn group_by_site<'a>(hosts: &[&'a str]) -> HashMap<&'a str, Vec<&'a str>> {
    let mut groups: HashMap<&str, Vec<&str>> = HashMap::new();
    for h in hosts {
        let site = h.split('-').next().unwrap_or("unknown");
        groups.entry(site).or_default().push(h);
    }
    groups
}

/// Exercise: build an ARP-style table from "ip mac" lines. A later line for the same IP
/// replaces the earlier MAC. Return the IPs whose MAC changed.
pub fn arp_table(lines: &[&str]) -> (HashMap<String, String>, Vec<String>) {
    let mut table = HashMap::new();
    let mut changed = Vec::new();
    for line in lines {
        let mut parts = line.split_whitespace();
        let (Some(ip), Some(mac)) = (parts.next(), parts.next()) else {
            continue;
        };
        let mac = mac.to_lowercase();
        match table.insert(ip.to_string(), mac.clone()) {
            Some(old) if old != mac => changed.push(ip.to_string()),
            _ => {}
        }
    }
    (table, changed)
}

fn main() {
    let log = "ERROR disk full\nWARN cpu high\nERROR link down\nINFO ok";
    let counts = count_levels(log);
    println!("errors: {}", counts.get("ERROR").copied().unwrap_or(0));
    println!("has DEBUG: {}", counts.contains_key("DEBUG"));

    let groups = group_by_site(&["sg-web-01", "my-db-01", "sg-db-02"]);
    let mut sites: Vec<_> = groups.keys().collect();
    sites.sort();
    for s in sites {
        println!("{s}: {:?}", groups[s]);
    }

    let (table, changed) = arp_table(&[
        "10.0.0.1 AA:BB:CC:00:00:01",
        "10.0.0.2 aa:bb:cc:00:00:02",
        "10.0.0.1 aa:bb:cc:00:00:99",
    ]);
    println!("{} entries, changed: {changed:?}", table.len());

    let mut ports: HashMap<&str, u16> = HashMap::from([("ssh", 22), ("https", 443)]);
    ports.remove("ssh");
    for (name, port) in &ports {
        println!("{name} -> {port}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let c = count_levels("ERROR a\nERROR b\nWARN c\n\n");
        assert_eq!(c["ERROR"], 2);
        assert_eq!(c.get("INFO"), None);
    }

    #[test]
    fn groups() {
        let g = group_by_site(&["sg-a", "my-b", "sg-c"]);
        assert_eq!(g["sg"], vec!["sg-a", "sg-c"]);
        assert_eq!(g.len(), 2);
    }

    #[test]
    fn arp_changes() {
        let (t, changed) = arp_table(&[
            "1.1.1.1 AA",
            "2.2.2.2 bb",
            "1.1.1.1 aa",
            "1.1.1.1 cc",
            "bad",
        ]);
        assert_eq!(t["1.1.1.1"], "cc");
        assert_eq!(changed, vec!["1.1.1.1"]); // AA -> aa is the same MAC
    }
}
