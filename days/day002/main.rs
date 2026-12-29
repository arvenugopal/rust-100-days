// Day 002: Variables & Mutability
pub fn solve(input: i32) -> i32 {
    input + 2
}

fn main() {
    let result = solve(10);
    println!("Day 002 (Variables & Mutability) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_002() {
        assert_eq!(solve(10), 12);
    }
}
