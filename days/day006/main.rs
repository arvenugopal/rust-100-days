// Day 006: Functions & Return Values
pub fn solve(input: i32) -> i32 {
    input + 6
}

fn main() {
    let result = solve(10);
    println!("Day 006 (Functions & Return Values) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_006() {
        assert_eq!(solve(10), 16);
    }
}
