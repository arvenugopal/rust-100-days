// Day 018: Associated Functions
pub fn solve(input: i32) -> i32 {
    input + 18
}

fn main() {
    let result = solve(10);
    println!("Day 018 (Associated Functions) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_018() {
        assert_eq!(solve(10), 28);
    }
}
