// Day 001b (bonus): From Source File to Running Program
// Source text goes in, the compiler checks it and writes a binary, and the
// binary runs on its own. This program looks at that process from the inside.

/// Which kind of build produced this binary.
pub fn build_kind() -> &'static str {
    if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    }
}

/// Exercise: the output name rustc gives a source file.
pub fn binary_name(source: &str, windows: bool) -> String {
    let stem = source.strip_suffix(".rs").unwrap_or(source);
    if windows {
        format!("{stem}.exe")
    } else {
        stem.to_string()
    }
}

/// Count lines that hold code: not blank, not a `//` comment.
pub fn count_lines_of_code(text: &str) -> usize {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("//"))
        .count()
}

fn main() {
    println!("this binary is a {} build", build_kind());
    println!("main.rs becomes {}", binary_name("main.rs", false));
    println!(
        "main.rs on Windows becomes {}",
        binary_name("main.rs", true)
    );

    let sample = "// a tiny program\n\nfn main() {\n    println!(\"hi\");\n}\n";
    println!("sample has {} lines of code", count_lines_of_code(sample));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_binaries() {
        assert_eq!(binary_name("hello.rs", false), "hello");
        assert_eq!(binary_name("hello.rs", true), "hello.exe");
        assert_eq!(binary_name("notes", false), "notes");
    }

    #[test]
    fn counts_only_code_lines() {
        let text = "// comment\n\nlet x = 1;\n   // indented comment\nlet y = 2;\n";
        assert_eq!(count_lines_of_code(text), 2);
    }

    #[test]
    fn build_kind_is_known() {
        assert!(["debug", "release"].contains(&build_kind()));
    }
}
