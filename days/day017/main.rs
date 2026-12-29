// Day 017: Methods & impl Blocks
pub fn solve(input: i32) -> i32 {
    input + 17
}

fn main() {
    let result = solve(10);
    println!("Day 017 (Methods & impl Blocks) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_017() {
        assert_eq!(solve(10), 27);
    }
}
