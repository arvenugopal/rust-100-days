// Day 043: Unit Tests (#[test])
pub fn solve(input: i32) -> i32 {
    input + 43
}

fn main() {
    let result = solve(10);
    println!("Day 043 (Unit Tests (#[test])) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_043() {
        assert_eq!(solve(10), 53);
    }
}
