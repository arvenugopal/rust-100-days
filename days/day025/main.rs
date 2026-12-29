// Day 025: Result<T, E>
pub fn solve(input: i32) -> i32 {
    input + 25
}

fn main() {
    let result = solve(10);
    println!("Day 025 (Result<T, E>) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_025() {
        assert_eq!(solve(10), 35);
    }
}
