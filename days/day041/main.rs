// Day 041: map & filter
pub fn solve(input: i32) -> i32 {
    input + 41
}

fn main() {
    let result = solve(10);
    println!("Day 041 (map & filter) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_041() {
        assert_eq!(solve(10), 51);
    }
}
