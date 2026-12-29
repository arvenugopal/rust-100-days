// Day 001: Hello Rust & Cargo
// A Rust program starts at fn main(). println! is a macro (note the !),
// and format! builds a String the same way println! prints one.

/// Build a greeting for one person.
pub fn greeting(name: &str) -> String {
    format!("Hello, {name}! Welcome to Rust.")
}

/// Exercise: centre `text` inside a line of `width` characters, padded with `fill`.
/// If the text is as wide as `width` or wider, return it unchanged.
pub fn banner(text: &str, width: usize, fill: char) -> String {
    let len = text.chars().count();
    if len >= width {
        return text.to_string();
    }
    let left = (width - len) / 2;
    let right = width - len - left;
    let pad = |n: usize| fill.to_string().repeat(n);
    format!("{}{}{}", pad(left), text, pad(right))
}

fn main() {
    println!("{}", banner(" Day 001 ", 30, '='));
    println!("{}", greeting("Rustacean"));
    // {:?} prints the Debug form, handy for checking what a value really holds.
    println!("{:?}", greeting("debug"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_by_name() {
        assert_eq!(greeting("Ana"), "Hello, Ana! Welcome to Rust.");
    }

    #[test]
    fn banner_centres_text() {
        assert_eq!(banner("hi", 6, '*'), "**hi**");
        assert_eq!(banner("odd", 6, '-'), "-odd--");
        assert_eq!(banner("too long", 3, '#'), "too long");
    }
}
