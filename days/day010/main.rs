// Day 010: Move Semantics
pub fn solve(input: i32) -> i32 {
    input + 10
}

fn main() {
    let result = solve(10);
    println!("Day 010 (Move Semantics) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_010() {
        assert_eq!(solve(10), 20);
    }
}
