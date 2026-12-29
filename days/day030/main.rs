// Day 030: HashMap<K, V>
pub fn solve(input: i32) -> i32 {
    input + 30
}

fn main() {
    let result = solve(10);
    println!("Day 030 (HashMap<K, V>) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_030() {
        assert_eq!(solve(10), 40);
    }
}
