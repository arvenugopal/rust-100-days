// Day 022: if let & while let
pub fn solve(input: i32) -> i32 {
    input + 22
}

fn main() {
    let result = solve(10);
    println!("Day 022 (if let & while let) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_022() {
        assert_eq!(solve(10), 32);
    }
}
