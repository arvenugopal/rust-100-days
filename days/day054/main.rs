// Day 054: Command-line args
// env::args() gives raw strings. Parse them once, in a function that takes a
// slice (easy to test), into a struct with real types.
use std::env;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Style {
    Plain,
    Shout,
}

#[derive(Debug, PartialEq)]
pub struct Options {
    pub name: String,
    pub count: u32,
    pub upper: bool,
    pub style: Style,
    pub sep: String, // exercise
}

pub const USAGE: &str =
    "usage: day054 [--count N] [--upper] [--style plain|shout] [--sep TEXT] NAME";

pub fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut opts = Options {
        name: String::new(),
        count: 1,
        upper: false,
        style: Style::Plain,
        sep: " ".to_string(),
    };
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        // accept both "--key value" and "--key=value"
        let (key, inline) = match arg.split_once('=') {
            Some((k, v)) if k.starts_with("--") => (k, Some(v.to_string())),
            _ => (arg.as_str(), None),
        };
        let mut value = |name: &str| -> Result<String, String> {
            if let Some(v) = inline.clone() {
                return Ok(v);
            }
            i += 1;
            args.get(i).cloned().ok_or(format!("{name} needs a value"))
        };
        match key {
            "--upper" => opts.upper = true,
            "--count" => {
                let v = value("--count")?;
                opts.count = v
                    .parse()
                    .map_err(|_| format!("--count must be a number, got {v:?}"))?;
            }
            "--style" => {
                opts.style = match value("--style")?.as_str() {
                    "plain" => Style::Plain,
                    "shout" => Style::Shout,
                    other => return Err(format!("unknown style {other:?}")),
                }
            }
            "--sep" => opts.sep = value("--sep")?,
            k if k.starts_with("--") => return Err(format!("unknown option {k}")),
            _ if opts.name.is_empty() => opts.name = arg.clone(),
            _ => return Err(format!("unexpected extra argument {arg:?}")),
        }
        i += 1;
    }
    if opts.name.is_empty() {
        return Err("a NAME is required".into());
    }
    Ok(opts)
}

pub fn render(o: &Options) -> String {
    let mut one = format!("hello {}", o.name);
    if o.style == Style::Shout {
        one.push('!');
    }
    if o.upper {
        one = one.to_uppercase();
    }
    vec![one; o.count as usize].join(&o.sep)
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect(); // skip the program path
    let args = if args.is_empty() {
        // no arguments given: show a demo instead of failing
        ["--count", "2", "--style=shout", "Asha"]
            .map(String::from)
            .to_vec()
    } else {
        args
    };
    match parse_args(&args) {
        Ok(opts) => println!("{}", render(&opts)),
        Err(e) => {
            eprintln!("error: {e}\n{USAGE}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn defaults_with_only_a_name() {
        let o = parse_args(&args(&["ravi"])).unwrap();
        assert_eq!((o.count, o.upper, o.style), (1, false, Style::Plain));
        assert_eq!(render(&o), "hello ravi");
    }

    #[test]
    fn both_value_forms_work() {
        let a = parse_args(&args(&["--count", "3", "x"])).unwrap();
        let b = parse_args(&args(&["--count=3", "x"])).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn flags_and_style() {
        let o = parse_args(&args(&[
            "--upper", "--style", "shout", "--count", "2", "mo",
        ]))
        .unwrap();
        assert_eq!(render(&o), "HELLO MO! HELLO MO!");
    }

    #[test]
    fn clear_errors() {
        assert_eq!(parse_args(&args(&[])).unwrap_err(), "a NAME is required");
        assert_eq!(
            parse_args(&args(&["--count", "two", "x"])).unwrap_err(),
            "--count must be a number, got \"two\""
        );
        assert_eq!(
            parse_args(&args(&["x", "--count"])).unwrap_err(),
            "--count needs a value"
        );
        assert!(parse_args(&args(&["--colour", "x"])).is_err());
        assert!(parse_args(&args(&["a", "b"])).is_err());
    }

    #[test]
    fn custom_separator() {
        let o = parse_args(&args(&["--sep=,", "--count", "3", "z"])).unwrap();
        assert_eq!(render(&o), "hello z,hello z,hello z");
    }
}
