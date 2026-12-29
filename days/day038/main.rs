// Day 038: Lifetimes in Structs
pub fn solve(input: i32) -> i32 {
    input + 38
}

fn main() {
    let result = solve(10);
    println!("Day 038 (Lifetimes in Structs) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_038() {
        assert_eq!(solve(10), 48);
    }
}
