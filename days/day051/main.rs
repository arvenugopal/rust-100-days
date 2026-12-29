// Day 051: Spawning Threads
pub fn solve(input: i32) -> i32 {
    input + 51
}

fn main() {
    let result = solve(10);
    println!("Day 051 (Spawning Threads) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_051() {
        assert_eq!(solve(10), 61);
    }
}
