// Day 078: Prompt Injection Defense
pub fn solve(input: i32) -> i32 {
    input + 78
}

fn main() {
    let result = solve(10);
    println!("Day 078 (Prompt Injection Defense) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_078() {
        assert_eq!(solve(10), 88);
    }
}
