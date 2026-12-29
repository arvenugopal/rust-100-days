// Day 015: Structs & Fields
// A struct names a group of related fields. Each field has a type. A struct owns
// its fields, so a String field is dropped along with the struct.

#[derive(Debug, Clone, PartialEq)]
pub struct Server {
    pub name: String,
    pub ip: [u8; 4],
    pub port: u16,
    pub healthy: bool,
}

/// Field init shorthand: `name` instead of `name: name`.
pub fn new_server(name: &str, ip: [u8; 4], port: u16) -> Server {
    let name = name.to_string();
    Server {
        name,
        ip,
        port,
        healthy: true,
    }
}

/// Struct update syntax: copy the rest of the fields from an existing value.
pub fn on_new_port(base: &Server, port: u16) -> Server {
    Server {
        port,
        ..base.clone()
    }
}

/// Exercise: mark every server whose name is in `down` as unhealthy, return how many changed.
pub fn mark_down(servers: &mut [Server], down: &[&str]) -> usize {
    let mut changed = 0;
    for s in servers.iter_mut() {
        if down.contains(&s.name.as_str()) && s.healthy {
            s.healthy = false;
            changed += 1;
        }
    }
    changed
}

pub fn endpoint(s: &Server) -> String {
    let [a, b, c, d] = s.ip;
    format!("{a}.{b}.{c}.{d}:{}", s.port)
}

fn main() {
    let web = new_server("web-01", [10, 0, 1, 10], 443);
    let admin = on_new_port(&web, 8443);
    println!("{}", endpoint(&web));
    println!("{}", endpoint(&admin));

    let mut fleet = vec![web, new_server("db-01", [10, 0, 2, 20], 5432)];
    let n = mark_down(&mut fleet, &["db-01"]);
    println!("{n} marked down");
    println!("{fleet:#?}"); // pretty Debug output, from #[derive(Debug)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_and_updates() {
        let s = new_server("web", [10, 0, 0, 1], 80);
        assert!(s.healthy);
        let t = on_new_port(&s, 8080);
        assert_eq!(t.port, 8080);
        assert_eq!(t.name, "web");
        assert_eq!(endpoint(&t), "10.0.0.1:8080");
    }

    #[test]
    fn marks_down_once() {
        let mut fleet = vec![
            new_server("a", [1, 1, 1, 1], 1),
            new_server("b", [2, 2, 2, 2], 2),
        ];
        assert_eq!(mark_down(&mut fleet, &["b", "zz"]), 1);
        assert!(!fleet[1].healthy);
        assert_eq!(mark_down(&mut fleet, &["b"]), 0);
    }
}
