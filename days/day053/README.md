# Day 053: File Reading & Writing

**Goal:** write, read and append files, read big files line by line, and handle file errors properly.

## Theory
- `std::fs::write(path, text)` creates or replaces a file. `fs::read_to_string(path)` reads the whole file into a `String`.
- Both return `io::Result<T>`. A missing file, no permission or a full disk comes back as `Err`, so use `?` and let the caller decide.
- `err.kind()` tells you what went wrong: `ErrorKind::NotFound`, `PermissionDenied`, and so on.
- For appending, open with `OpenOptions::new().append(true).create(true).open(path)` and write with `writeln!(file, ...)`.
- For large files, don't read everything at once. `BufReader::new(file).lines()` gives one line at a time.
- `Path` and `PathBuf` build paths that work on every OS: `dir.join("notes.txt")`. Avoid gluing strings with `/`.
- `std::env::temp_dir()` is a safe place for scratch files in tests. Give each test its own file name so tests running in parallel don't collide.

## Code in `main.rs`
- `save_notes` and `load_notes` write and read a list of notes, one per line.
- `append_log` adds a line to a log file, creating it the first time.
- `count_matching_lines` reads a file line by line with `BufReader` and counts lines that contain a word.
- `read_or_default` turns `NotFound` into an empty list but passes other errors up.
- Every function returns `io::Result`, and the tests use files in the temp folder.

## Exercise
Write `copy_upper(from, to)` that reads one file and writes its text in uppercase to another, returning the number of bytes written. Test it with two temp files.

## Run it
```bash
cd days/day053
rustc --edition 2021 --test main.rs -o /tmp/day053_test && /tmp/day053_test
rustc --edition 2021 main.rs -o /tmp/day053 && /tmp/day053
```
