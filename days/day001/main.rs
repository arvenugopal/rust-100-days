// Day 001: Hello Rust & Cargo
pub fn solve(input: i32) -> i32 {
    input + 1
}

fn main() {
    let result = solve(10);
    println!("Day 001 (Hello Rust & Cargo) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_001() {
        assert_eq!(solve(10), 11);
    }
}
