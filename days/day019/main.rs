// Day 019: Enums & Variants
pub fn solve(input: i32) -> i32 {
    input + 19
}

fn main() {
    let result = solve(10);
    println!("Day 019 (Enums & Variants) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_019() {
        assert_eq!(solve(10), 29);
    }
}
