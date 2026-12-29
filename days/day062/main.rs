// Day 062: Futures & Polling
pub fn solve(input: i32) -> i32 {
    input + 62
}

fn main() {
    let result = solve(10);
    println!("Day 062 (Futures & Polling) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_062() {
        assert_eq!(solve(10), 72);
    }
}
