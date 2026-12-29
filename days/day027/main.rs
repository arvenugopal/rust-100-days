// Day 027: Custom Error Enums
pub fn solve(input: i32) -> i32 {
    input + 27
}

fn main() {
    let result = solve(10);
    println!("Day 027 (Custom Error Enums) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_027() {
        assert_eq!(solve(10), 37);
    }
}
