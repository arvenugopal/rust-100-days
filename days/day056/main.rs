// Day 056: JSON Parsing Basics
pub fn solve(input: i32) -> i32 {
    input + 56
}

fn main() {
    let result = solve(10);
    println!("Day 056 (JSON Parsing Basics) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_056() {
        assert_eq!(solve(10), 66);
    }
}
