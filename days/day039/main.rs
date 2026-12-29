// Day 039: Closures & Fn Traits
// A closure is an anonymous function that can capture variables from where it's
// written: `|x| x > limit`. How it uses what it captures decides its trait:
//   Fn     reads captured values (can be called many times),
//   FnMut  changes captured values,
//   FnOnce consumes captured values (can be called once).

/// Takes any Fn: called once per item.
pub fn filter_by<T: Copy>(items: &[T], keep: impl Fn(T) -> bool) -> Vec<T> {
    items.iter().copied().filter(|&x| keep(x)).collect()
}

/// Returns a closure. `move` copies `limit` into it so it outlives this function.
pub fn over(limit: u32) -> impl Fn(u32) -> bool {
    move |x| x > limit
}

/// FnMut: the closure keeps a running count.
pub fn apply_each(items: &[u32], mut f: impl FnMut(u32)) {
    for &i in items {
        f(i);
    }
}

/// FnOnce: the closure is called exactly once, so it may consume what it captured.
pub fn finish<F: FnOnce() -> String>(f: F) -> String {
    f()
}

/// Exercise: a rate limiter as a closure. It allows `max` calls, then refuses.
pub fn limiter(max: u32) -> impl FnMut() -> bool {
    let mut used = 0;
    move || {
        if used < max {
            used += 1;
            true
        } else {
            false
        }
    }
}

/// A named step: different closures can share one type once boxed as `dyn Fn`.
pub type Step = (&'static str, Box<dyn Fn(&str) -> String>);

/// Store different closures in one Vec with Box<dyn Fn>.
pub fn pipeline() -> Vec<Step> {
    vec![
        ("trim", Box::new(|s: &str| s.trim().to_string())),
        ("lower", Box::new(|s: &str| s.to_lowercase())),
        ("dashes", Box::new(|s: &str| s.replace(' ', "-"))),
    ]
}

fn main() {
    let numbers = [12, 48, 7, 130, 22];
    let big = over(40);
    println!("over 40: {:?}", filter_by(&numbers, &big));
    println!("even: {:?}", filter_by(&numbers, |x| x % 2 == 0));

    let mut total = 0;
    apply_each(&numbers, |x| total += x); // FnMut borrows `total` mutably
    println!("total {total}");

    let report = String::from("all tasks done");
    println!("{}", finish(move || report)); // FnOnce: `report` moves into the closure and out

    let mut allow = limiter(2);
    println!("{} {} {}", allow(), allow(), allow());

    let mut name = String::from("  Hello Rust World ");
    for (step, f) in pipeline() {
        name = f(&name);
        println!("{step}: {name:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fn_closures() {
        assert_eq!(filter_by(&[1, 50, 3], over(10)), vec![50]);
        let threshold = 2;
        assert_eq!(filter_by(&[1, 2, 3], |x| x >= threshold), vec![2, 3]);
    }

    #[test]
    fn fnmut_and_fnonce() {
        let mut seen = Vec::new();
        apply_each(&[3, 1], |x| seen.push(x));
        assert_eq!(seen, vec![3, 1]);
        let s = String::from("done");
        assert_eq!(finish(move || s), "done");
    }

    #[test]
    fn limiter_counts() {
        let mut l = limiter(2);
        assert!(l());
        assert!(l());
        assert!(!l());
        let mut other = limiter(1);
        assert!(other()); // each closure has its own counter
    }

    #[test]
    fn boxed_pipeline() {
        let out = pipeline()
            .iter()
            .fold(" A B ".to_string(), |s, (_, f)| f(&s));
        assert_eq!(out, "a-b");
    }
}
