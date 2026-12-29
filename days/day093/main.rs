// Day 093: Planner Agent
pub fn solve(input: i32) -> i32 {
    input + 93
}

fn main() {
    let result = solve(10);
    println!("Day 093 (Planner Agent) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_093() {
        assert_eq!(solve(10), 103);
    }
}
