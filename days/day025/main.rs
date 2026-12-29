// Day 025: Result<T, E>
// Result<T, E> is Ok(value) or Err(error). Use it for anything that can fail for
// reasons outside your control: bad input, a missing file, a refused connection.

#[derive(Debug, PartialEq)]
pub enum CidrError {
    MissingSlash,
    BadAddress(String),
    BadPrefix(String),
}

/// Parse "10.0.0.0/24" into (octets, prefix length).
pub fn parse_cidr(s: &str) -> Result<([u8; 4], u8), CidrError> {
    let (addr, prefix) = match s.split_once('/') {
        Some(parts) => parts,
        None => return Err(CidrError::MissingSlash),
    };
    let parts: Vec<&str> = addr.split('.').collect();
    if parts.len() != 4 {
        return Err(CidrError::BadAddress(addr.to_string()));
    }
    let mut octets = [0u8; 4];
    for (i, p) in parts.iter().enumerate() {
        octets[i] = match p.parse() {
            Ok(v) => v,
            Err(_) => return Err(CidrError::BadAddress(addr.to_string())),
        };
    }
    let prefix: u8 = match prefix.parse() {
        Ok(v) if v <= 32 => v,
        _ => return Err(CidrError::BadPrefix(prefix.to_string())),
    };
    Ok((octets, prefix))
}

/// Results compose with combinators too.
pub fn prefix_len_or_zero(s: &str) -> u8 {
    parse_cidr(s).map(|(_, p)| p).unwrap_or(0)
}

/// Exercise: split a list into the CIDRs that parsed and the error messages for the rest.
pub fn partition_cidrs(list: &[&str]) -> (Vec<([u8; 4], u8)>, Vec<String>) {
    let mut good = Vec::new();
    let mut bad = Vec::new();
    for s in list {
        match parse_cidr(s) {
            Ok(c) => good.push(c),
            Err(e) => bad.push(format!("{s}: {e:?}")),
        }
    }
    (good, bad)
}

fn main() {
    for s in ["10.0.0.0/24", "10.0.0.0", "10.0.300.0/24", "10.0.0.0/40"] {
        match parse_cidr(s) {
            Ok((o, p)) => println!("{s}: network {o:?} /{p}"),
            Err(e) => println!("{s}: error {e:?}"),
        }
    }
    println!("prefix {}", prefix_len_or_zero("192.168.1.0/26"));
    let (good, bad) = partition_cidrs(&["10.0.0.0/8", "nope", "172.16.0.0/12"]);
    println!("{} good, bad: {bad:?}", good.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_good_cidr() {
        assert_eq!(parse_cidr("10.0.0.0/24"), Ok(([10, 0, 0, 0], 24)));
    }

    #[test]
    fn reports_each_error() {
        assert_eq!(parse_cidr("10.0.0.0"), Err(CidrError::MissingSlash));
        assert_eq!(
            parse_cidr("10.0.300.0/24"),
            Err(CidrError::BadAddress("10.0.300.0".into()))
        );
        assert_eq!(
            parse_cidr("10.0.0.0/33"),
            Err(CidrError::BadPrefix("33".into()))
        );
        assert!(matches!(
            parse_cidr("1.2.3/8"),
            Err(CidrError::BadAddress(_))
        ));
    }

    #[test]
    fn partitions() {
        let (g, b) = partition_cidrs(&["10.0.0.0/8", "x/1", "1.1.1.1/32"]);
        assert_eq!(g.len(), 2);
        assert_eq!(b, vec!["x/1: BadAddress(\"x\")"]);
        assert_eq!(prefix_len_or_zero("bad"), 0);
    }
}
