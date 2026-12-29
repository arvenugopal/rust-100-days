// Day 080: Audit log hashing
// Each entry's hash covers the previous hash plus its own content, so editing
// or deleting any entry breaks the chain from that point on.
// FNV-1a is for learning; real logs use SHA-256 (the sha2 crate).

pub fn fnv1a64(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in data {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

pub fn to_hex(h: u64) -> String {
    format!("{h:016x}")
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub seq: u64,
    pub time: u64,
    pub actor: String,
    pub action: String,
    pub prev: String,
    pub hash: String,
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('|', "\\p")
        .replace('\n', "\\n")
}

fn content(seq: u64, time: u64, actor: &str, action: &str) -> String {
    format!("{seq}|{time}|{}|{}", esc(actor), esc(action))
}

pub const GENESIS: &str = "0000000000000000";

#[derive(Debug, Default)]
pub struct AuditLog {
    pub entries: Vec<Entry>,
}

impl AuditLog {
    pub fn append(&mut self, time: u64, actor: &str, action: &str) -> &Entry {
        let seq = self.entries.len() as u64;
        let prev = self
            .entries
            .last()
            .map(|e| e.hash.clone())
            .unwrap_or_else(|| GENESIS.to_string());
        let hash = to_hex(fnv1a64(
            format!("{prev}|{}", content(seq, time, actor, action)).as_bytes(),
        ));
        self.entries.push(Entry {
            seq,
            time,
            actor: actor.into(),
            action: action.into(),
            prev,
            hash,
        });
        self.entries.last().unwrap()
    }

    /// Ok, or the index of the first entry that doesn't check out.
    pub fn verify(&self) -> Result<(), usize> {
        let mut prev = GENESIS.to_string();
        for (i, e) in self.entries.iter().enumerate() {
            let expected = to_hex(fnv1a64(
                format!("{prev}|{}", content(e.seq, e.time, &e.actor, &e.action)).as_bytes(),
            ));
            if e.prev != prev || e.hash != expected || e.seq != i as u64 {
                return Err(i);
            }
            prev = e.hash.clone();
        }
        Ok(())
    }

    /// Exercise: one line per entry.
    pub fn export(&self) -> String {
        self.entries
            .iter()
            .map(|e| {
                format!(
                    "{}|{}|{}",
                    content(e.seq, e.time, &e.actor, &e.action),
                    e.prev,
                    e.hash
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn import(text: &str) -> Result<AuditLog, String> {
        fn unesc(s: &str) -> String {
            s.replace("\\p", "|")
                .replace("\\n", "\n")
                .replace("\\\\", "\\")
        }
        let mut log = AuditLog::default();
        for (i, line) in text.lines().enumerate() {
            let f: Vec<&str> = line.split('|').collect();
            if f.len() != 6 {
                return Err(format!("line {} has {} fields, expected 6", i + 1, f.len()));
            }
            let num = |s: &str| {
                s.parse::<u64>()
                    .map_err(|_| format!("line {}: bad number {s:?}", i + 1))
            };
            log.entries.push(Entry {
                seq: num(f[0])?,
                time: num(f[1])?,
                actor: unesc(f[2]),
                action: unesc(f[3]),
                prev: f[4].into(),
                hash: f[5].into(),
            });
        }
        log.verify()
            .map_err(|i| format!("line {} does not match the chain", i + 1))?;
        Ok(log)
    }
}

fn main() {
    println!("fnv1a64(\"hello\") = {}", to_hex(fnv1a64(b"hello")));
    println!("fnv1a64(\"hellp\") = {}", to_hex(fnv1a64(b"hellp")));

    let mut log = AuditLog::default();
    log.append(1_700_000_000, "agent", "word_count text=report.txt");
    log.append(1_700_000_005, "agent", "add a=2 b=3");
    log.append(1_700_000_010, "asha", "approved send_email to team");
    log.append(1_700_000_012, "agent", "send_email to team");
    for e in &log.entries {
        println!(
            "{} {} {:<6} {:<32} {}",
            e.seq, e.prev, e.actor, e.action, e.hash
        );
    }
    println!("verify: {:?}", log.verify());

    let mut edited = AuditLog {
        entries: log.entries.clone(),
    };
    edited.entries[2].action = "approved send_email to everyone".into();
    println!("after editing entry 2: {:?}", edited.verify());

    let mut deleted = AuditLog {
        entries: log.entries.clone(),
    };
    deleted.entries.remove(1);
    println!("after deleting entry 1: {:?}", deleted.verify());

    let text = log.export();
    println!("round trip ok: {}", AuditLog::import(&text).is_ok());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> AuditLog {
        let mut l = AuditLog::default();
        l.append(1, "a", "one");
        l.append(2, "b", "two | with bar");
        l.append(3, "c", "three\nlines");
        l
    }

    #[test]
    fn known_fnv_values() {
        assert_eq!(fnv1a64(b""), 0xcbf29ce484222325);
        assert_eq!(to_hex(fnv1a64(b"a")), "af63dc4c8601ec8c");
    }

    #[test]
    fn chain_links() {
        let l = sample();
        assert_eq!(l.entries[0].prev, GENESIS);
        assert_eq!(l.entries[1].prev, l.entries[0].hash);
        assert_eq!(l.verify(), Ok(()));
    }

    #[test]
    fn edits_and_deletes_are_caught() {
        let mut l = sample();
        l.entries[1].actor = "mallory".into();
        assert_eq!(l.verify(), Err(1));
        let mut l = sample();
        l.entries.remove(0);
        assert_eq!(l.verify(), Err(0));
        let mut l = sample();
        l.entries.pop();
        assert_eq!(
            l.verify(),
            Ok(()),
            "cutting the tail is not caught: store the last hash elsewhere"
        );
    }

    #[test]
    fn export_import_round_trip() {
        let l = sample();
        let back = AuditLog::import(&l.export()).unwrap();
        assert_eq!(back.entries, l.entries);
    }

    #[test]
    fn import_reports_bad_line() {
        let text = sample()
            .export()
            .replace("|two \\p with bar|", "|two \\p with BAR|");
        assert_eq!(
            AuditLog::import(&text).unwrap_err(),
            "line 2 does not match the chain"
        );
        assert!(AuditLog::import("1|2|3")
            .unwrap_err()
            .contains("expected 6"));
    }
}
