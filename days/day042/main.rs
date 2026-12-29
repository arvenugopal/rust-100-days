// Day 042: fold & collect
pub fn solve(input: i32) -> i32 {
    input + 42
}

fn main() {
    let result = solve(10);
    println!("Day 042 (fold & collect) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_042() {
        assert_eq!(solve(10), 52);
    }
}
