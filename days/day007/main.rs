// Day 007: If/Else Expressions
pub fn solve(input: i32) -> i32 {
    input + 7
}

fn main() {
    let result = solve(10);
    println!("Day 007 (If/Else Expressions) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_007() {
        assert_eq!(solve(10), 17);
    }
}
