// Day 034: Traits & Implementations
pub fn solve(input: i32) -> i32 {
    input + 34
}

fn main() {
    let result = solve(10);
    println!("Day 034 (Traits & Implementations) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_034() {
        assert_eq!(solve(10), 44);
    }
}
