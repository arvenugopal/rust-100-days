// Day 021: Option<T> & Some/None
pub fn solve(input: i32) -> i32 {
    input + 21
}

fn main() {
    let result = solve(10);
    println!("Day 021 (Option<T> & Some/None) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_021() {
        assert_eq!(solve(10), 31);
    }
}
