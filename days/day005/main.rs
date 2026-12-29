// Day 005: Tuples & Arrays
pub fn solve(input: i32) -> i32 {
    input + 5
}

fn main() {
    let result = solve(10);
    println!("Day 005 (Tuples & Arrays) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_005() {
        assert_eq!(solve(10), 15);
    }
}
