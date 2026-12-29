// Day 044: Test Assertions & should_panic
pub fn solve(input: i32) -> i32 {
    input + 44
}

fn main() {
    let result = solve(10);
    println!("Day 044 (Test Assertions & should_panic) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_044() {
        assert_eq!(solve(10), 54);
    }
}
