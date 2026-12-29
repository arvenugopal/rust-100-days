// Day 045: Doc Tests
pub fn solve(input: i32) -> i32 {
    input + 45
}

fn main() {
    let result = solve(10);
    println!("Day 045 (Doc Tests) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_045() {
        assert_eq!(solve(10), 55);
    }
}
