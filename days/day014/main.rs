// Day 014: Array & Vec Slices
pub fn solve(input: i32) -> i32 {
    input + 14
}

fn main() {
    let result = solve(10);
    println!("Day 014 (Array & Vec Slices) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_014() {
        assert_eq!(solve(10), 24);
    }
}
