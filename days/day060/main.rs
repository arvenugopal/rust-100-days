// Day 060: Newtype Pattern
pub fn solve(input: i32) -> i32 {
    input + 60
}

fn main() {
    let result = solve(10);
    println!("Day 060 (Newtype Pattern) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_060() {
        assert_eq!(solve(10), 70);
    }
}
