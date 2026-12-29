// Day 048: RefCell<T> Interior Mutability
pub fn solve(input: i32) -> i32 {
    input + 48
}

fn main() {
    let result = solve(10);
    println!("Day 048 (RefCell<T> Interior Mutability) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_048() {
        assert_eq!(solve(10), 58);
    }
}
