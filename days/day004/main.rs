// Day 004: Scalar Types
pub fn solve(input: i32) -> i32 {
    input + 4
}

fn main() {
    let result = solve(10);
    println!("Day 004 (Scalar Types) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_004() {
        assert_eq!(solve(10), 14);
    }
}
