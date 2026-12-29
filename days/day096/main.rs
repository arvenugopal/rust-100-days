// Day 096: Human Approval Gate
pub fn solve(input: i32) -> i32 {
    input + 96
}

fn main() {
    let result = solve(10);
    println!("Day 096 (Human Approval Gate) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_096() {
        assert_eq!(solve(10), 106);
    }
}
