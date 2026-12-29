// Day 023: Modules & Visibility
pub fn solve(input: i32) -> i32 {
    input + 23
}

fn main() {
    let result = solve(10);
    println!("Day 023 (Modules & Visibility) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_023() {
        assert_eq!(solve(10), 33);
    }
}
