// Day 029: Strings (String vs &str)
pub fn solve(input: i32) -> i32 {
    input + 29
}

fn main() {
    let result = solve(10);
    println!("Day 029 (Strings (String vs &str)) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_029() {
        assert_eq!(solve(10), 39);
    }
}
