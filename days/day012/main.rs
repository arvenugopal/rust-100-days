// Day 012: Mutable Borrowing (&mut T)
pub fn solve(input: i32) -> i32 {
    input + 12
}

fn main() {
    let result = solve(10);
    println!("Day 012 (Mutable Borrowing (&mut T)) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_012() {
        assert_eq!(solve(10), 22);
    }
}
