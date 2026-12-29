// Day 089: Cosine / Overlap Scoring
pub fn solve(input: i32) -> i32 {
    input + 89
}

fn main() {
    let result = solve(10);
    println!("Day 089 (Cosine / Overlap Scoring) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_089() {
        assert_eq!(solve(10), 99);
    }
}
