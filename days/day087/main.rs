// Day 087: Stopword Filtering
pub fn solve(input: i32) -> i32 {
    input + 87
}

fn main() {
    let result = solve(10);
    println!("Day 087 (Stopword Filtering) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_087() {
        assert_eq!(solve(10), 97);
    }
}
