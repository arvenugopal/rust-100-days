// Day 009: Ownership Basics
pub fn solve(input: i32) -> i32 {
    input + 9
}

fn main() {
    let result = solve(10);
    println!("Day 009 (Ownership Basics) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_009() {
        assert_eq!(solve(10), 19);
    }
}
