// Day 040: Iterators & next()
pub fn solve(input: i32) -> i32 {
    input + 40
}

fn main() {
    let result = solve(10);
    println!("Day 040 (Iterators & next()) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_040() {
        assert_eq!(solve(10), 50);
    }
}
