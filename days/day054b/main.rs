// Day 054b (bonus): Mini App: a Grade Report Tool
// One small command-line program built from the basics: modules, file input,
// a trait with two policies, a streamed report, and tests for each part.

mod parse {
    #[derive(Debug, Clone, PartialEq)]
    pub struct Student {
        pub name: String,
        pub score: u32,
    }

    /// Read "name,score" lines. Skip blanks and `#` comments. Errors name the line.
    pub fn students(text: &str) -> Result<Vec<Student>, String> {
        let mut out = Vec::new();
        for (index, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let line_no = index + 1;
            let (name, score) = line
                .split_once(',')
                .ok_or(format!("line {line_no}: expected name,score"))?;
            let name = name.trim();
            if name.is_empty() {
                return Err(format!("line {line_no}: name is empty"));
            }
            let score: u32 = score.trim().parse().map_err(|_| {
                format!(
                    "line {line_no}: score {:?} is not a whole number",
                    score.trim()
                )
            })?;
            if score > 100 {
                return Err(format!("line {line_no}: score {score} is above 100"));
            }
            out.push(Student {
                name: name.to_string(),
                score,
            });
        }
        Ok(out)
    }
}

mod policy {
    /// A grading rule. `average` is the class average, for rules that need it.
    pub trait GradePolicy {
        fn grade(&self, score: u32, average: f64) -> char;
    }

    /// Fixed bands: the same for every class.
    pub struct FixedPolicy;

    impl GradePolicy for FixedPolicy {
        fn grade(&self, score: u32, _average: f64) -> char {
            match score {
                85..=100 => 'A',
                70..=84 => 'B',
                50..=69 => 'C',
                _ => 'F',
            }
        }
    }

    /// Relative to the class: A is 10+ above average, B is 0-10 above,
    /// C is up to 15 below, F is further below than that.
    pub struct CurvePolicy;

    impl GradePolicy for CurvePolicy {
        fn grade(&self, score: u32, average: f64) -> char {
            let diff = f64::from(score) - average;
            if diff >= 10.0 {
                'A'
            } else if diff >= 0.0 {
                'B'
            } else if diff >= -15.0 {
                'C'
            } else {
                'F'
            }
        }
    }

    /// Choose a policy by name.
    pub fn by_name(name: &str) -> Result<Box<dyn GradePolicy>, String> {
        match name {
            "fixed" => Ok(Box::new(FixedPolicy)),
            "curve" => Ok(Box::new(CurvePolicy)),
            other => Err(format!("unknown policy {other:?}: use fixed or curve")),
        }
    }
}

mod report {
    use super::parse::Student;
    use super::policy::GradePolicy;
    use std::io::{self, Write};

    pub fn average(students: &[Student]) -> f64 {
        if students.is_empty() {
            return 0.0;
        }
        let total: u32 = students.iter().map(|s| s.score).sum();
        f64::from(total) / students.len() as f64
    }

    /// Write the table and summary to any writer, one line at a time.
    pub fn write(
        out: &mut impl Write,
        students: &[Student],
        policy: &dyn GradePolicy,
    ) -> io::Result<()> {
        let avg = average(students);
        writeln!(out, "{:<12} {:>5}  grade", "name", "score")?;
        for s in students {
            writeln!(
                out,
                "{:<12} {:>5}  {}",
                s.name,
                s.score,
                policy.grade(s.score, avg)
            )?;
        }
        match students.iter().max_by_key(|s| s.score) {
            Some(top) => writeln!(
                out,
                "summary: {} students, average {avg:.1}, highest {} ({})",
                students.len(),
                top.name,
                top.score
            ),
            None => writeln!(out, "summary: no students"),
        }
    }
}

mod cli {
    #[derive(Debug, PartialEq)]
    pub struct Config {
        pub path: Option<String>,
        pub policy: String,
    }

    /// Turn the arguments (without the program name) into a Config.
    pub fn parse(args: &[String]) -> Result<Config, String> {
        let mut path = None;
        let mut policy = "fixed".to_string();
        let mut iter = args.iter();
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--policy" => policy = iter.next().ok_or("--policy needs a value")?.clone(),
                flag if flag.starts_with("--") => return Err(format!("unknown option {flag}")),
                file if path.is_none() => path = Some(file.to_string()),
                extra => return Err(format!("unexpected argument {extra}")),
            }
        }
        Ok(Config { path, policy })
    }
}

const SAMPLE: &str = "# built-in sample\nasha,91\nravi,58\nmeena,77\njoel,66\npriya,84\nomar,59\n";

fn run(args: &[String]) -> Result<(), String> {
    let config = cli::parse(args)?;
    let text = match &config.path {
        Some(path) => {
            std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?
        }
        None => SAMPLE.to_string(),
    };
    let students = parse::students(&text)?;
    let policy = policy::by_name(&config.policy)?;

    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());
    report::write(&mut out, &students, policy.as_ref()).map_err(|e| e.to_string())?;
    std::io::Write::flush(&mut out).map_err(|e| e.to_string())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(message) = run(&args) {
        eprintln!("error: {message}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_and_skips_comments() {
        let list = parse::students("# head\n\nasha, 91\nravi,58\n").unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(
            list[0],
            parse::Student {
                name: "asha".into(),
                score: 91
            }
        );
    }

    #[test]
    fn parse_errors_name_the_line() {
        assert_eq!(
            parse::students("asha,91\nravi").unwrap_err(),
            "line 2: expected name,score"
        );
        assert!(parse::students("x,abc")
            .unwrap_err()
            .contains("not a whole number"));
        assert!(parse::students("x,101").unwrap_err().contains("above 100"));
        assert!(parse::students(",50")
            .unwrap_err()
            .contains("name is empty"));
    }

    #[test]
    fn fixed_policy_bands() {
        let p = policy::FixedPolicy;
        use policy::GradePolicy;
        assert_eq!(p.grade(85, 0.0), 'A');
        assert_eq!(p.grade(84, 0.0), 'B');
        assert_eq!(p.grade(50, 0.0), 'C');
        assert_eq!(p.grade(49, 0.0), 'F');
    }

    #[test]
    fn curve_policy_follows_the_class() {
        let p = policy::CurvePolicy;
        use policy::GradePolicy;
        assert_eq!(p.grade(80, 70.0), 'A');
        assert_eq!(p.grade(70, 70.0), 'B');
        assert_eq!(p.grade(56, 70.0), 'C');
        assert_eq!(p.grade(54, 70.0), 'F');
        assert!(policy::by_name("other").is_err());
    }

    #[test]
    fn report_matches_what_a_user_sees() {
        let students = parse::students("asha,90\nravi,50\n").unwrap();
        let mut buffer = Vec::new();
        report::write(&mut buffer, &students, &policy::FixedPolicy).unwrap();
        let text = String::from_utf8(buffer).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[1], "asha            90  A");
        assert_eq!(lines[2], "ravi            50  C");
        assert_eq!(
            lines[3],
            "summary: 2 students, average 70.0, highest asha (90)"
        );
    }

    #[test]
    fn cli_options() {
        assert_eq!(
            cli::parse(&strings(&["m.csv", "--policy", "curve"])).unwrap(),
            cli::Config {
                path: Some("m.csv".into()),
                policy: "curve".into()
            }
        );
        assert_eq!(cli::parse(&[]).unwrap().policy, "fixed");
        assert!(cli::parse(&strings(&["--policy"])).is_err());
        assert!(cli::parse(&strings(&["--fast"])).is_err());
        assert!(cli::parse(&strings(&["a.csv", "b.csv"])).is_err());
    }

    #[test]
    fn end_to_end_with_a_real_file() {
        let path = std::env::temp_dir().join("day054b_marks_test.csv");
        std::fs::write(&path, "asha,91\nravi,58\n").unwrap();
        let args = strings(&[path.to_str().unwrap(), "--policy", "curve"]);
        assert!(run(&args).is_ok());
        std::fs::remove_file(&path).unwrap();
        assert!(run(&strings(&["/no/such/file.csv"]))
            .unwrap_err()
            .starts_with("cannot read"));
    }
}
