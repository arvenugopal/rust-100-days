// Day 003: Shadowing & Constants
pub fn solve(input: i32) -> i32 {
    input + 3
}

fn main() {
    let result = solve(10);
    println!("Day 003 (Shadowing & Constants) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_003() {
        assert_eq!(solve(10), 13);
    }
}
