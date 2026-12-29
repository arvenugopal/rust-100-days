// Day 036: Trait Bounds & where
pub fn solve(input: i32) -> i32 {
    input + 36
}

fn main() {
    let result = solve(10);
    println!("Day 036 (Trait Bounds & where) -> {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_036() {
        assert_eq!(solve(10), 46);
    }
}
