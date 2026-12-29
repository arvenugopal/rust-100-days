// Day 050: Mutex<T> & Locks
pub fn solve(input: i32) -> i32 {
    input + 50
}

fn main() {
    let result = solve(10);
    println!("Day 050 (Mutex<T> & Locks) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_050() {
        assert_eq!(solve(10), 60);
    }
}
