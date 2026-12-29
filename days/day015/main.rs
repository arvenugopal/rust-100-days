// Day 015: Structs & Fields
pub fn solve(input: i32) -> i32 {
    input + 15
}

fn main() {
    let result = solve(10);
    println!("Day 015 (Structs & Fields) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_015() {
        assert_eq!(solve(10), 25);
    }
}
