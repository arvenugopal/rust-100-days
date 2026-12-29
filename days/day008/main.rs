// Day 008: Loops (loop, while, for)
pub fn solve(input: i32) -> i32 {
    input + 8
}

fn main() {
    let result = solve(10);
    println!("Day 008 (Loops (loop, while, for)) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_008() {
        assert_eq!(solve(10), 18);
    }
}
