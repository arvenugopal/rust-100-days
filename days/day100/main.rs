// Day 100: Day 100 Review & Capstone Prep
pub fn solve(input: i32) -> i32 {
    input + 100
}

fn main() {
    let result = solve(10);
    println!("Day 100 (Day 100 Review & Capstone Prep) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_100() {
        assert_eq!(solve(10), 110);
    }
}
