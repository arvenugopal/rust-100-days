// Day 016: Tuple Structs & Unit Structs
pub fn solve(input: i32) -> i32 {
    input + 16
}

fn main() {
    let result = solve(10);
    println!("Day 016 (Tuple Structs & Unit Structs) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_016() {
        assert_eq!(solve(10), 26);
    }
}
