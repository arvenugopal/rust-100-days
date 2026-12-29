// Day 028: Vectors (Vec<T>)
pub fn solve(input: i32) -> i32 {
    input + 28
}

fn main() {
    let result = solve(10);
    println!("Day 028 (Vectors (Vec<T>)) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_028() {
        assert_eq!(solve(10), 38);
    }
}
