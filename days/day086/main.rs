// Day 086: Document Chunking
pub fn solve(input: i32) -> i32 {
    input + 86
}

fn main() {
    let result = solve(10);
    println!("Day 086 (Document Chunking) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_086() {
        assert_eq!(solve(10), 96);
    }
}
