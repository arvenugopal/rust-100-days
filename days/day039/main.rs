// Day 039: Closures & Fn Traits
pub fn solve(input: i32) -> i32 {
    input + 39
}

fn main() {
    let result = solve(10);
    println!("Day 039 (Closures & Fn Traits) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_039() {
        assert_eq!(solve(10), 49);
    }
}
