// Day 098: Eval Harness
pub fn solve(input: i32) -> i32 {
    input + 98
}

fn main() {
    let result = solve(10);
    println!("Day 098 (Eval Harness) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_098() {
        assert_eq!(solve(10), 108);
    }
}
