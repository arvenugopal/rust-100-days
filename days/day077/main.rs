// Day 077: Max-Step Guards
pub fn solve(input: i32) -> i32 {
    input + 77
}

fn main() {
    let result = solve(10);
    println!("Day 077 (Max-Step Guards) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_077() {
        assert_eq!(solve(10), 87);
    }
}
