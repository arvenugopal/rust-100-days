// Day 007: If/Else Expressions
// `if` is an expression: it produces a value, so both branches must return the same type.
// Conditions must be bool; Rust never treats 0 or "" as false.

/// Grade a score out of 100.
pub fn grade(score: u32) -> &'static str {
    if score >= 90 {
        "A"
    } else if score >= 75 {
        "B"
    } else if score >= 50 {
        "C"
    } else {
        "F"
    }
}

/// `if` used as a value inside `let`: both branches give a &str.
pub fn result_line(name: &str, score: u32, pass_mark: u32) -> String {
    let result = if score >= pass_mark {
        "passed"
    } else {
        "failed"
    };
    format!("{name} {result} with {score}")
}

/// Exercise: put an age into a group.
pub fn age_group(age: u32) -> &'static str {
    if age < 13 {
        "child"
    } else if age < 20 {
        "teen"
    } else if age < 60 {
        "adult"
    } else {
        "senior"
    }
}

fn main() {
    for s in [95, 80, 62, 30] {
        println!("{s} -> {}", grade(s));
    }
    println!("{}", result_line("Asha", 72, 50));
    for age in [8, 15, 34, 70] {
        println!("{age} -> {}", age_group(age));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grades() {
        assert_eq!(grade(90), "A");
        assert_eq!(grade(89), "B");
        assert_eq!(grade(50), "C");
        assert_eq!(grade(49), "F");
    }

    #[test]
    fn results() {
        assert_eq!(result_line("Ravi", 49, 50), "Ravi failed with 49");
        assert_eq!(result_line("Asha", 50, 50), "Asha passed with 50");
    }

    #[test]
    fn age_groups() {
        assert_eq!(age_group(12), "child");
        assert_eq!(age_group(13), "teen");
        assert_eq!(age_group(20), "adult");
        assert_eq!(age_group(60), "senior");
    }
}
