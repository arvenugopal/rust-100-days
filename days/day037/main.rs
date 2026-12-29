// Day 037: Lifetimes Basics
pub fn solve(input: i32) -> i32 {
    input + 37
}

fn main() {
    let result = solve(10);
    println!("Day 037 (Lifetimes Basics) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_037() {
        assert_eq!(solve(10), 47);
    }
}
