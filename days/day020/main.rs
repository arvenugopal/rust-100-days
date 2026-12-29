// Day 020: Match & Exhaustiveness
pub fn solve(input: i32) -> i32 {
    input + 20
}

fn main() {
    let result = solve(10);
    println!("Day 020 (Match & Exhaustiveness) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_020() {
        assert_eq!(solve(10), 30);
    }
}
