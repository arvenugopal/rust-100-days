// Day 073: Tool Schema Definitions
pub fn solve(input: i32) -> i32 {
    input + 73
}

fn main() {
    let result = solve(10);
    println!("Day 073 (Tool Schema Definitions) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_073() {
        assert_eq!(solve(10), 83);
    }
}
