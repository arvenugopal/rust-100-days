// Day 072: Token Counting & Budgets
pub fn solve(input: i32) -> i32 {
    input + 72
}

fn main() {
    let result = solve(10);
    println!("Day 072 (Token Counting & Budgets) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_072() {
        assert_eq!(solve(10), 82);
    }
}
