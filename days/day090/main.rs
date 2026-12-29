// Day 090: Top-K Retrieval
pub fn solve(input: i32) -> i32 {
    input + 90
}

fn main() {
    let result = solve(10);
    println!("Day 090 (Top-K Retrieval) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_090() {
        assert_eq!(solve(10), 100);
    }
}
