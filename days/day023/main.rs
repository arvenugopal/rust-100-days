// Day 023: Modules & Visibility
// `mod` groups code into namespaces. Everything is private to its module unless
// marked `pub`. A struct can be public while its fields stay private, so callers
// must go through functions that keep it valid.

pub mod net {
    /// Public struct, private field: only `Ipv4::parse` can build one.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Ipv4 {
        octets: [u8; 4],
    }

    impl Ipv4 {
        pub fn parse(s: &str) -> Option<Ipv4> {
            let parts: Vec<&str> = s.split('.').collect();
            if parts.len() != 4 {
                return None;
            }
            let mut octets = [0u8; 4];
            for (i, p) in parts.iter().enumerate() {
                octets[i] = p.parse().ok()?;
            }
            Some(Ipv4 { octets })
        }

        pub fn is_private(&self) -> bool {
            helpers::in_private_range(self.octets)
        }

        pub fn octets(&self) -> [u8; 4] {
            self.octets
        }
    }

    /// Private module: invisible outside `net`.
    mod helpers {
        pub fn in_private_range(o: [u8; 4]) -> bool {
            o[0] == 10 || (o[0] == 172 && (16..=31).contains(&o[1])) || (o[0] == 192 && o[1] == 168)
        }
    }

    pub mod dns {
        /// pub(crate): usable anywhere in this crate, not by outside users of a library.
        pub(crate) fn is_valid_label(label: &str) -> bool {
            !label.is_empty()
                && label.len() <= 63
                && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                && !label.starts_with('-')
                && !label.ends_with('-')
        }

        /// Exercise: a hostname is valid when every dot-separated label is valid.
        pub fn is_valid_hostname(name: &str) -> bool {
            name.len() <= 253 && name.split('.').all(is_valid_label)
        }
    }
}

fn main() {
    let ip = net::Ipv4::parse("172.20.1.5").expect("valid address");
    println!("{ip:?} private: {}", ip.is_private());
    println!("octets {:?}", ip.octets());
    // let bad = net::Ipv4 { octets: [999, 0, 0, 1] }; // error: field `octets` is private
    // net::helpers::in_private_range([10, 0, 0, 1]); // error: module `helpers` is private
    for h in ["core-01.dc1.example.com", "-bad.example.com", "a..b"] {
        println!("{h}: {}", net::dns::is_valid_hostname(h));
    }
}

#[cfg(test)]
mod tests {
    use super::net::{dns, Ipv4};

    #[test]
    fn parses_and_classifies() {
        assert!(Ipv4::parse("10.1.2.3").unwrap().is_private());
        assert!(Ipv4::parse("192.168.0.1").unwrap().is_private());
        assert!(Ipv4::parse("172.31.0.1").unwrap().is_private());
        assert!(!Ipv4::parse("172.32.0.1").unwrap().is_private());
        assert!(!Ipv4::parse("8.8.8.8").unwrap().is_private());
        assert_eq!(Ipv4::parse("256.0.0.1"), None);
        assert_eq!(Ipv4::parse("1.2.3"), None);
    }

    #[test]
    fn hostnames() {
        assert!(dns::is_valid_hostname("core-01.dc1.example.com"));
        assert!(!dns::is_valid_hostname("-bad.example.com"));
        assert!(!dns::is_valid_hostname("a..b"));
        assert!(!dns::is_valid_hostname("under_score.com"));
    }
}
