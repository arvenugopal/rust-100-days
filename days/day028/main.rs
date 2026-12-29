// Day 028: Vectors (Vec<T>)
// Vec<T> is a growable list on the heap. It owns its elements. Use `get` for
// access that might be out of range, `[i]` only when you know it's in range.

#[derive(Debug, Clone, PartialEq)]
pub struct Sample {
    pub host: String,
    pub rtt_ms: u32,
}

pub fn sample(host: &str, rtt_ms: u32) -> Sample {
    Sample {
        host: host.to_string(),
        rtt_ms,
    }
}

/// Keep only the last `max` samples, like a bounded buffer.
pub fn push_bounded(buf: &mut Vec<Sample>, s: Sample, max: usize) {
    buf.push(s);
    if buf.len() > max {
        let extra = buf.len() - max;
        buf.drain(..extra);
    }
}

/// Sort by latency, slowest first, and return the top `n` host names.
pub fn slowest(samples: &[Sample], n: usize) -> Vec<String> {
    let mut sorted = samples.to_vec();
    sorted.sort_by(|a, b| b.rtt_ms.cmp(&a.rtt_ms).then(a.host.cmp(&b.host)));
    sorted.into_iter().take(n).map(|s| s.host).collect()
}

/// Exercise: the median RTT (lower middle value for an even count), or None if empty.
pub fn median_rtt(samples: &[Sample]) -> Option<u32> {
    if samples.is_empty() {
        return None;
    }
    let mut v: Vec<u32> = samples.iter().map(|s| s.rtt_ms).collect();
    v.sort_unstable();
    Some(v[(v.len() - 1) / 2])
}

fn main() {
    let mut v: Vec<u32> = Vec::with_capacity(4); // reserve space up front
    v.push(10);
    v.extend([30, 20]);
    v.insert(0, 5);
    println!("{v:?} len {} cap>= {}", v.len(), v.capacity());
    println!("v[1]={} get(9)={:?} last={:?}", v[1], v.get(9), v.last());
    v.retain(|&x| x != 30);
    v.sort();
    v.dedup();
    println!("after retain/sort: {v:?}, contains 20: {}", v.contains(&20));

    let mut buf = Vec::new();
    for (i, rtt) in [12, 48, 7, 130, 22].iter().enumerate() {
        push_bounded(&mut buf, sample(&format!("h{i}"), *rtt), 3);
    }
    println!("last three: {buf:?}");
    let all = vec![sample("a", 12), sample("b", 130), sample("c", 48)];
    println!("slowest two: {:?}", slowest(&all, 2));
    println!("median: {:?}", median_rtt(&all));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_buffer_keeps_newest() {
        let mut b = Vec::new();
        for i in 0..5 {
            push_bounded(&mut b, sample(&i.to_string(), i), 2);
        }
        assert_eq!(b, vec![sample("3", 3), sample("4", 4)]);
    }

    #[test]
    fn slowest_first_with_ties_by_name() {
        let s = vec![sample("b", 10), sample("a", 10), sample("c", 50)];
        assert_eq!(slowest(&s, 2), vec!["c", "a"]);
    }

    #[test]
    fn medians() {
        assert_eq!(median_rtt(&[]), None);
        assert_eq!(median_rtt(&[sample("a", 5)]), Some(5));
        let s = vec![
            sample("a", 9),
            sample("b", 1),
            sample("c", 5),
            sample("d", 7),
        ];
        assert_eq!(median_rtt(&s), Some(5));
    }
}
