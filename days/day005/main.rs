// Day 005: Tuples & Arrays
// A tuple groups a fixed number of values of different types: (String, String).
// An array holds a fixed number of values of one type: [u32; 3]. Both live on the stack.

/// Split a full name into (first, last). A single word has an empty last name.
pub fn split_name(full: &str) -> (String, String) {
    match full.trim().split_once(' ') {
        Some((first, last)) => (first.to_string(), last.trim().to_string()),
        None => (full.trim().to_string(), String::new()),
    }
}

/// Exercise: format a [major, minor, patch] array as a version string.
pub fn version(parts: [u32; 3]) -> String {
    let [major, minor, patch] = parts; // destructure the array
    format!("{major}.{minor}.{patch}")
}

/// Lowest and highest of five temperatures.
pub fn min_max(temps: [i32; 5]) -> (i32, i32) {
    let mut min = temps[0];
    let mut max = temps[0];
    for &t in temps.iter() {
        if t < min {
            min = t;
        }
        if t > max {
            max = t;
        }
    }
    (min, max)
}

fn main() {
    let (first, last) = split_name("Asha Rao"); // destructure the tuple
    println!("first={first} last={last}");

    let point = (3, -2); // (x, y)
    println!("x {} y {}", point.0, point.1); // index fields with .0 .1

    println!("version {}", version([1, 4, 2]));
    let zeros = [0u32; 3]; // [value; length]
    println!("start at {}", version(zeros));

    let (low, high) = min_max([31, 28, 35, 26, 33]);
    println!("low {low}, high {high}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_names() {
        assert_eq!(split_name("Asha Rao"), ("Asha".into(), "Rao".into()));
        assert_eq!(split_name("Ravi"), ("Ravi".into(), String::new()));
    }

    #[test]
    fn formats_versions() {
        assert_eq!(version([1, 4, 2]), "1.4.2");
    }

    #[test]
    fn finds_min_and_max() {
        assert_eq!(min_max([31, 28, 35, 26, 33]), (26, 35));
        assert_eq!(min_max([-5, 0, 5, -10, 1]), (-10, 5));
    }
}
