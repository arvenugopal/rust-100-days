// Day 006: Functions & Return Values
// Parameters always have types. The return type follows ->. A block's last
// expression (no semicolon) is its value; `return` is for leaving early.

/// Usable host addresses in an IPv4 prefix (/0 to /32).
/// /31 has 2 usable addresses (point-to-point links, RFC 3021) and /32 has 1.
pub fn usable_hosts(prefix_len: u8) -> u64 {
    if prefix_len > 32 {
        return 0; // early return for invalid input
    }
    let total = 1u64 << (32 - prefix_len);
    match prefix_len {
        32 => 1,
        31 => 2,
        _ => total - 2, // minus network and broadcast
    }
}

/// Return two values at once with a tuple.
pub fn split_seconds(total: u64) -> (u64, u64) {
    (total / 60, total % 60)
}

/// Exercise: subnet mask from a prefix length, e.g. 24 -> "255.255.255.0".
pub fn prefix_to_mask(prefix_len: u8) -> String {
    let bits: u32 = if prefix_len == 0 {
        0
    } else {
        u32::MAX << (32 - u32::from(prefix_len.min(32)))
    };
    let o = bits.to_be_bytes();
    format!("{}.{}.{}.{}", o[0], o[1], o[2], o[3])
}

fn main() {
    for p in [8, 24, 30, 31, 32] {
        println!("/{p}: mask {} hosts {}", prefix_to_mask(p), usable_hosts(p));
    }
    let (m, s) = split_seconds(125);
    println!("125 s = {m} min {s} s");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_counts() {
        assert_eq!(usable_hosts(24), 254);
        assert_eq!(usable_hosts(30), 2);
        assert_eq!(usable_hosts(31), 2);
        assert_eq!(usable_hosts(32), 1);
        assert_eq!(usable_hosts(0), 4_294_967_294);
        assert_eq!(usable_hosts(33), 0);
    }

    #[test]
    fn splits_time() {
        assert_eq!(split_seconds(125), (2, 5));
    }

    #[test]
    fn masks() {
        assert_eq!(prefix_to_mask(24), "255.255.255.0");
        assert_eq!(prefix_to_mask(20), "255.255.240.0");
        assert_eq!(prefix_to_mask(32), "255.255.255.255");
        assert_eq!(prefix_to_mask(0), "0.0.0.0");
    }
}
