// Day 028: Vectors (Vec<T>)
// Vec<T> is a growable list on the heap. It owns its elements. Use `get` for
// access that might be out of range, `[i]` only when you know it's in range.

#[derive(Debug, Clone, PartialEq)]
pub struct Score {
    pub name: String,
    pub points: u32,
}

pub fn score(name: &str, points: u32) -> Score {
    Score {
        name: name.to_string(),
        points,
    }
}

/// Keep only the last `max` items, like a bounded history.
pub fn push_bounded(buf: &mut Vec<Score>, s: Score, max: usize) {
    buf.push(s);
    if buf.len() > max {
        let extra = buf.len() - max;
        buf.drain(..extra);
    }
}

/// Sort by points, highest first (ties by name), and return the top `n` names.
pub fn top(scores: &[Score], n: usize) -> Vec<String> {
    let mut sorted = scores.to_vec();
    sorted.sort_by(|a, b| b.points.cmp(&a.points).then(a.name.cmp(&b.name)));
    sorted.into_iter().take(n).map(|s| s.name).collect()
}

/// Exercise: the median points (lower middle value for an even count), or None if empty.
pub fn median(scores: &[Score]) -> Option<u32> {
    if scores.is_empty() {
        return None;
    }
    let mut v: Vec<u32> = scores.iter().map(|s| s.points).collect();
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

    let mut recent = Vec::new();
    for (i, pts) in [12, 48, 7, 130, 22].iter().enumerate() {
        push_bounded(&mut recent, score(&format!("player{i}"), *pts), 3);
    }
    println!("last three: {recent:?}");
    let all = vec![score("Asha", 72), score("Ravi", 91), score("Meena", 85)];
    println!("top two: {:?}", top(&all, 2));
    println!("median: {:?}", median(&all));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_keeps_newest() {
        let mut b = Vec::new();
        for i in 0..5 {
            push_bounded(&mut b, score(&i.to_string(), i), 2);
        }
        assert_eq!(b, vec![score("3", 3), score("4", 4)]);
    }

    #[test]
    fn top_with_ties_by_name() {
        let s = vec![score("b", 10), score("a", 10), score("c", 50)];
        assert_eq!(top(&s, 2), vec!["c", "a"]);
    }

    #[test]
    fn medians() {
        assert_eq!(median(&[]), None);
        assert_eq!(median(&[score("a", 5)]), Some(5));
        let s = vec![score("a", 9), score("b", 1), score("c", 5), score("d", 7)];
        assert_eq!(median(&s), Some(5));
    }
}
