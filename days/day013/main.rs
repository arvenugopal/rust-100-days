// Day 013: String Slices (&str)
pub fn solve(input: i32) -> i32 {
    input + 13
}

fn main() {
    let result = solve(10);
    println!("Day 013 (String Slices (&str)) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_013() {
        assert_eq!(solve(10), 23);
    }
}
