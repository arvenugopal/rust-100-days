// Day 011: Borrowing (&T)
pub fn solve(input: i32) -> i32 {
    input + 11
}

fn main() {
    let result = solve(10);
    println!("Day 011 (Borrowing (&T)) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_011() {
        assert_eq!(solve(10), 21);
    }
}
