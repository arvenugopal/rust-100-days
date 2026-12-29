// Day 046: Smart Pointers: Box<T>
pub fn solve(input: i32) -> i32 {
    input + 46
}

fn main() {
    let result = solve(10);
    println!("Day 046 (Smart Pointers: Box<T>) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_046() {
        assert_eq!(solve(10), 56);
    }
}
