// Day 005: Tuples & Arrays
// A tuple groups a fixed number of values of different types: (String, u16).
// An array holds a fixed number of values of one type: [u8; 4]. Both live on the stack.

/// Split "host:port" into a tuple. Bad input gives port 0.
pub fn split_endpoint(endpoint: &str) -> (String, u16) {
    match endpoint.rsplit_once(':') {
        Some((host, port)) => (host.to_string(), port.parse().unwrap_or(0)),
        None => (endpoint.to_string(), 0),
    }
}

/// Exercise: format four octets as a dotted-quad IPv4 address.
pub fn dotted_quad(octets: [u8; 4]) -> String {
    let [a, b, c, d] = octets; // destructure the array
    format!("{a}.{b}.{c}.{d}")
}

/// Smallest and largest value in a fixed-size array of latencies (ms).
pub fn min_max(latencies: [u32; 5]) -> (u32, u32) {
    let mut min = latencies[0];
    let mut max = latencies[0];
    for &v in latencies.iter() {
        if v < min {
            min = v;
        }
        if v > max {
            max = v;
        }
    }
    (min, max)
}

fn main() {
    let (host, port) = split_endpoint("db.internal:5432"); // destructure the tuple
    println!("host={host} port={port}");

    let pair = (200, "OK");
    println!("status {} {}", pair.0, pair.1); // index tuple fields with .0 .1

    let gateway = [192, 168, 1, 1];
    println!("gateway {}", dotted_quad(gateway));
    let zeros = [0u8; 4]; // [value; length]
    println!("zeros {}", dotted_quad(zeros));

    let (lo, hi) = min_max([12, 9, 31, 7, 18]);
    println!("latency min {lo} ms, max {hi} ms");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_endpoints() {
        assert_eq!(split_endpoint("db:5432"), ("db".to_string(), 5432));
        assert_eq!(split_endpoint("db"), ("db".to_string(), 0));
        assert_eq!(split_endpoint("db:http"), ("db".to_string(), 0));
    }

    #[test]
    fn formats_ipv4() {
        assert_eq!(dotted_quad([10, 0, 0, 254]), "10.0.0.254");
    }

    #[test]
    fn finds_min_and_max() {
        assert_eq!(min_max([12, 9, 31, 7, 18]), (7, 31));
    }
}
