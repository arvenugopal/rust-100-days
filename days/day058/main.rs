// Day 058: Builder Pattern
pub fn solve(input: i32) -> i32 {
    input + 58
}

fn main() {
    let result = solve(10);
    println!("Day 058 (Builder Pattern) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_058() {
        assert_eq!(solve(10), 68);
    }
}
