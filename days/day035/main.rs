// Day 035: Default Trait Methods
pub fn solve(input: i32) -> i32 {
    input + 35
}

fn main() {
    let result = solve(10);
    println!("Day 035 (Default Trait Methods) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_035() {
        assert_eq!(solve(10), 45);
    }
}
