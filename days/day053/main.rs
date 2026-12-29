// Day 053: File reading & writing
// fs::write / fs::read_to_string for whole files, OpenOptions to append,
// BufReader for line-by-line reading. Every call returns io::Result.
use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, BufReader, ErrorKind, Write};
use std::path::{Path, PathBuf};

pub fn save_notes(path: &Path, notes: &[&str]) -> io::Result<()> {
    fs::write(path, notes.join("\n"))
}

pub fn load_notes(path: &Path) -> io::Result<Vec<String>> {
    let text = fs::read_to_string(path)?;
    Ok(text.lines().map(|l| l.to_string()).collect())
}

pub fn append_log(path: &Path, line: &str) -> io::Result<()> {
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(file, "{line}")
}

/// Reads one line at a time, so even a huge file uses little memory.
pub fn count_matching_lines(path: &Path, word: &str) -> io::Result<usize> {
    let reader = BufReader::new(fs::File::open(path)?);
    let mut count = 0;
    for line in reader.lines() {
        if line?.contains(word) {
            count += 1;
        }
    }
    Ok(count)
}

/// A missing file means "no notes yet"; any other error is passed up.
pub fn read_or_default(path: &Path) -> io::Result<Vec<String>> {
    match load_notes(path) {
        Ok(notes) => Ok(notes),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

/// Exercise: copy a file, uppercasing the text. Returns bytes written.
pub fn copy_upper(from: &Path, to: &Path) -> io::Result<usize> {
    let upper = fs::read_to_string(from)?.to_uppercase();
    fs::write(to, &upper)?;
    Ok(upper.len())
}

/// A file in the temp folder, unique to this process and name.
pub fn temp_file(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("day053_{}_{name}", std::process::id()))
}

fn main() -> io::Result<()> {
    let notes = temp_file("notes.txt");
    save_notes(&notes, &["buy milk", "call mum", "pay rent"])?;
    println!("loaded: {:?}", load_notes(&notes)?);

    let log = temp_file("app.log");
    for msg in ["started", "user asha logged in", "stopped"] {
        append_log(&log, msg)?;
    }
    println!(
        "log lines with 'user': {}",
        count_matching_lines(&log, "user")?
    );

    let missing = temp_file("does_not_exist.txt");
    println!("missing file gives: {:?}", read_or_default(&missing)?);
    match fs::read_to_string(&missing) {
        Ok(_) => println!("unexpected"),
        Err(e) => println!("reading it directly: {:?}", e.kind()),
    }

    let copy = temp_file("notes_upper.txt");
    println!("copied {} bytes", copy_upper(&notes, &copy)?);

    for p in [notes, log, copy] {
        fs::remove_file(p)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_then_load() -> io::Result<()> {
        let p = temp_file("t_save.txt");
        save_notes(&p, &["a", "b c"])?;
        assert_eq!(load_notes(&p)?, vec!["a", "b c"]);
        fs::remove_file(p)
    }

    #[test]
    fn append_creates_then_adds() -> io::Result<()> {
        let p = temp_file("t_append.log");
        let _ = fs::remove_file(&p);
        append_log(&p, "one")?;
        append_log(&p, "two")?;
        assert_eq!(fs::read_to_string(&p)?, "one\ntwo\n");
        assert_eq!(count_matching_lines(&p, "o")?, 2);
        fs::remove_file(p)
    }

    #[test]
    fn missing_file_is_empty_but_open_still_errors() {
        let p = temp_file("t_missing.txt");
        assert_eq!(read_or_default(&p).unwrap(), Vec::<String>::new());
        assert_eq!(
            count_matching_lines(&p, "x").unwrap_err().kind(),
            ErrorKind::NotFound
        );
    }

    #[test]
    fn copy_upper_writes_new_file() -> io::Result<()> {
        let (a, b) = (temp_file("t_in.txt"), temp_file("t_out.txt"));
        fs::write(&a, "hi rust")?;
        assert_eq!(copy_upper(&a, &b)?, 7);
        assert_eq!(fs::read_to_string(&b)?, "HI RUST");
        fs::remove_file(a)?;
        fs::remove_file(b)
    }
}
