// Day 097: Rollback on Failure
pub fn solve(input: i32) -> i32 {
    input + 97
}

fn main() {
    let result = solve(10);
    println!("Day 097 (Rollback on Failure) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_097() {
        assert_eq!(solve(10), 107);
    }
}
