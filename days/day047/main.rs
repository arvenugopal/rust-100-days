// Day 047: Rc<T> Reference Counting
pub fn solve(input: i32) -> i32 {
    input + 47
}

fn main() {
    let result = solve(10);
    println!("Day 047 (Rc<T> Reference Counting) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_047() {
        assert_eq!(solve(10), 57);
    }
}
