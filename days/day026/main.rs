// Day 026: The ? Operator
pub fn solve(input: i32) -> i32 {
    input + 26
}

fn main() {
    let result = solve(10);
    println!("Day 026 (The ? Operator) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_026() {
        assert_eq!(solve(10), 36);
    }
}
