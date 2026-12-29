// Day 070: Retry with Backoff
pub fn solve(input: i32) -> i32 {
    input + 70
}

fn main() {
    let result = solve(10);
    println!("Day 070 (Retry with Backoff) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_070() {
        assert_eq!(solve(10), 80);
    }
}
