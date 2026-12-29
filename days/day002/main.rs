// Day 002: Variables & Mutability
// `let` bindings are immutable unless marked `mut`. The compiler refuses to
// change an immutable value, so state only changes where you said it could.

/// Count how many attempts it takes until `succeeds_on` (1-based), up to `max_retries`.
/// Returns the number of attempts made.
pub fn attempts_until_success(succeeds_on: u32, max_retries: u32) -> u32 {
    let mut attempts = 0; // must be mut: it changes in the loop
    while attempts < max_retries {
        attempts += 1;
        if attempts == succeeds_on {
            break;
        }
    }
    attempts
}

/// Exercise: total bytes across packets, using a mutable accumulator.
pub fn total_bytes(packet_sizes: &[u32]) -> u64 {
    let mut total: u64 = 0;
    for size in packet_sizes {
        total += u64::from(*size);
    }
    total
}

fn main() {
    let host = "10.0.0.1"; // immutable: never reassigned
    let mut port = 8080;
    println!("first try {host}:{port}");
    port = 8443; // allowed because `port` is mut
    println!("then {host}:{port}");

    let tries = attempts_until_success(3, 5);
    println!("succeeded after {tries} attempts");

    let bytes = total_bytes(&[1500, 1500, 64]);
    println!("total bytes: {bytes}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_at_first_success() {
        assert_eq!(attempts_until_success(3, 5), 3);
    }

    #[test]
    fn gives_up_at_max_retries() {
        assert_eq!(attempts_until_success(10, 4), 4);
    }

    #[test]
    fn sums_packet_sizes() {
        assert_eq!(total_bytes(&[1500, 1500, 64]), 3064);
        assert_eq!(total_bytes(&[]), 0);
        // u64 accumulator: no overflow even past u32::MAX
        assert_eq!(total_bytes(&[u32::MAX, 1]), 4_294_967_296);
    }
}
