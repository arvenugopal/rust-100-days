// Day 091: Grounded Prompting
pub fn solve(input: i32) -> i32 {
    input + 91
}

fn main() {
    let result = solve(10);
    println!("Day 091 (Grounded Prompting) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_091() {
        assert_eq!(solve(10), 101);
    }
}
