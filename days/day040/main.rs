// Day 040: Iterators & next()
// An iterator is anything with `fn next(&mut self) -> Option<Item>`. `for` loops
// call next() for you. Implement Iterator for your own type and you get every
// adapter (map, filter, take, sum, collect...) for free.

/// Yields every IPv4 host address in a range, as u32. Inclusive at both ends.
pub struct HostRange {
    next: u32,
    end: u32,
    done: bool,
}

impl HostRange {
    pub fn new(start: [u8; 4], end: [u8; 4]) -> Self {
        let (s, e) = (u32::from_be_bytes(start), u32::from_be_bytes(end));
        HostRange {
            next: s,
            end: e,
            done: s > e,
        }
    }
}

impl Iterator for HostRange {
    type Item = [u8; 4];

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let current = self.next;
        if current == self.end {
            self.done = true; // stop after the last address without overflowing
        } else {
            self.next += 1;
        }
        Some(current.to_be_bytes())
    }
}

pub fn dotted(o: [u8; 4]) -> String {
    format!("{}.{}.{}.{}", o[0], o[1], o[2], o[3])
}

/// Exercise: an iterator of backoff delays that doubles each time and stops at `max`.
pub struct Backoff {
    current: u64,
    max: u64,
}

impl Backoff {
    pub fn new(base: u64, max: u64) -> Self {
        Backoff { current: base, max }
    }
}

impl Iterator for Backoff {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        if self.current > self.max {
            return None;
        }
        let d = self.current;
        self.current = self.current.saturating_mul(2);
        Some(d)
    }
}

fn main() {
    let mut r = HostRange::new([10, 0, 0, 254], [10, 0, 1, 1]);
    println!("first by hand: {:?}", r.next().map(dotted)); // calling next() directly
    for ip in r {
        println!("then {}", dotted(ip));
    }

    let usable: Vec<String> = HostRange::new([192, 168, 1, 0], [192, 168, 1, 255])
        .filter(|o| o[3] != 0 && o[3] != 255) // skip network and broadcast
        .take(3)
        .map(dotted)
        .collect();
    println!("first usable: {usable:?}");

    let delays: Vec<u64> = Backoff::new(100, 1_000).collect();
    println!(
        "backoff {delays:?}, total wait {} ms",
        Backoff::new(100, 1_000).sum::<u64>()
    );

    let v: Vec<u32> = (1..=3).collect();
    let mut it = v.iter(); // the standard collections give iterators too
    println!(
        "{:?} {:?} {:?} {:?}",
        it.next(),
        it.next(),
        it.next(),
        it.next()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_crosses_octet_boundary() {
        let ips: Vec<String> = HostRange::new([10, 0, 0, 255], [10, 0, 1, 1])
            .map(dotted)
            .collect();
        assert_eq!(ips, vec!["10.0.0.255", "10.0.1.0", "10.0.1.1"]);
    }

    #[test]
    fn range_edges() {
        assert_eq!(HostRange::new([1, 1, 1, 1], [1, 1, 1, 1]).count(), 1);
        assert_eq!(HostRange::new([1, 1, 1, 2], [1, 1, 1, 1]).count(), 0);
        let last: Vec<_> = HostRange::new([255, 255, 255, 254], [255, 255, 255, 255]).collect();
        assert_eq!(last.len(), 2); // no overflow at the top of the address space
    }

    #[test]
    fn backoff() {
        assert_eq!(
            Backoff::new(100, 1_000).collect::<Vec<_>>(),
            vec![100, 200, 400, 800]
        );
        assert_eq!(Backoff::new(5, 1).next(), None);
    }
}
