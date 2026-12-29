// Day 079: Secret redaction
// Replace secrets and personal data with labels before text is logged or sent
// anywhere. Card numbers must pass the Luhn checksum to cut false alarms.
use std::collections::BTreeMap;

/// Luhn checksum used by payment cards.
pub fn luhn_ok(digits: &str) -> bool {
    let ds: Vec<u32> = digits.chars().filter_map(|c| c.to_digit(10)).collect();
    if ds.len() < 13 || ds.len() > 19 {
        return false;
    }
    let sum: u32 = ds
        .iter()
        .rev()
        .enumerate()
        .map(|(i, &d)| {
            if i % 2 == 1 {
                if d * 2 > 9 {
                    d * 2 - 9
                } else {
                    d * 2
                }
            } else {
                d
            }
        })
        .sum();
    sum.is_multiple_of(10)
}

fn is_email(t: &str) -> bool {
    match t.split_once('@') {
        Some((user, domain)) => !user.is_empty() && domain.contains('.') && !domain.ends_with('.'),
        None => false,
    }
}

fn is_api_key(t: &str) -> bool {
    let prefixes = ["sk-", "sk_live_", "ghp_", "xoxb-", "AKIA"];
    prefixes
        .iter()
        .any(|p| t.starts_with(p) && t.len() >= p.len() + 16)
}

fn is_long_hex(t: &str) -> bool {
    t.len() >= 32 && t.chars().all(|c| c.is_ascii_hexdigit())
}

/// Exercise: 10 to 13 digits, optional leading +.
fn is_phone(t: &str) -> bool {
    let digits = t.strip_prefix('+').unwrap_or(t);
    (10..=13).contains(&digits.len()) && digits.chars().all(|c| c.is_ascii_digit())
}

fn classify(core: &str) -> Option<&'static str> {
    let digits_only: String = core.chars().filter(|c| *c != '-').collect();
    if is_email(core) {
        Some("EMAIL")
    } else if is_api_key(core) {
        Some("API_KEY")
    } else if digits_only.chars().all(|c| c.is_ascii_digit()) && luhn_ok(&digits_only) {
        Some("CARD")
    } else if is_phone(core) {
        Some("PHONE")
    } else if is_long_hex(core) {
        Some("SECRET")
    } else {
        None
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct Report {
    pub counts: BTreeMap<&'static str, usize>,
}

/// Joins runs of short digit groups ("4111 1111 1111 1111") into one token.
fn join_digit_groups(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        let digits = word.trim_end_matches(|c: char| c.is_ascii_punctuation());
        let is_group =
            !digits.is_empty() && digits.len() <= 4 && digits.chars().all(|c| c.is_ascii_digit());
        let joinable = match out.last() {
            Some(last) => {
                is_group
                    && last.len() >= 4
                    && last.len() < 19
                    && last.chars().all(|c| c.is_ascii_digit())
            }
            None => false,
        };
        match out.last_mut() {
            Some(last) if joinable => last.push_str(word),
            _ => out.push(word.to_string()),
        }
    }
    out
}

pub fn redact(text: &str) -> (String, Report) {
    let mut report = Report::default();
    let mut words = Vec::new();
    let mut hide_next_value = false;
    for token in join_digit_groups(text) {
        // keep surrounding punctuation like "(", ",", "." outside the label
        let start = token
            .find(|c: char| c.is_alphanumeric() || c == '+')
            .unwrap_or(token.len());
        let end = token
            .rfind(|c: char| c.is_alphanumeric())
            .map(|i| i + 1)
            .unwrap_or(start);
        let (pre, core, post) = (
            &token[..start],
            &token[start..end.max(start)],
            &token[end.max(start)..],
        );

        let lower = core.to_lowercase();
        let secret_pair = core.split_once(['=', ':']).filter(|(k, v)| {
            ["password", "passwd", "pwd", "token", "secret"].contains(&k.to_lowercase().as_str())
                && !v.is_empty()
        });
        if let Some((key, _)) = secret_pair {
            *report.counts.entry("PASSWORD").or_insert(0) += 1;
            words.push(format!("{pre}{key}=[PASSWORD]{post}"));
            continue;
        }
        if hide_next_value && !core.is_empty() {
            hide_next_value = false;
            *report.counts.entry("PASSWORD").or_insert(0) += 1;
            words.push(format!("{pre}[PASSWORD]{post}"));
            continue;
        }
        if lower == "password" && post.starts_with(':') {
            hide_next_value = true; // "password: hunter2"
        }
        match classify(core) {
            Some(label) => {
                *report.counts.entry(label).or_insert(0) += 1;
                words.push(format!("{pre}[{label}]{post}"));
            }
            None => words.push(token.clone()),
        }
    }
    (words.join(" "), report)
}

fn main() {
    let log = "user asha@example.com paid with 4111 1111 1111 1111 (order 1234567812345678), \
               key sk-live0123456789abcdefXYZ, password: hunter2, call +919876543210 in 2025.";
    let (clean, report) = redact(log);
    println!("{clean}");
    println!("found: {:?}", report.counts);
    println!("luhn 4111111111111111: {}", luhn_ok("4111111111111111"));
    println!("luhn 1234567812345678: {}", luhn_ok("1234567812345678"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luhn() {
        assert!(luhn_ok("4111111111111111"));
        assert!(luhn_ok("5500 0000 0000 0004"));
        assert!(!luhn_ok("4111111111111112"));
        assert!(!luhn_ok("1234"));
    }

    #[test]
    fn emails_and_keys() {
        let (t, r) = redact("mail ravi@shop.in now, key ghp_abcdefghijklmnop1234");
        assert_eq!(t, "mail [EMAIL] now, key [API_KEY]");
        assert_eq!(r.counts.len(), 2);
    }

    #[test]
    fn cards_with_spaces_or_dashes() {
        assert_eq!(redact("card 4111 1111 1111 1111.").0, "card [CARD].");
        assert_eq!(redact("card 4111-1111-1111-1111").0, "card [CARD]");
        assert_eq!(
            redact("order 1234567812345678").0,
            "order 1234567812345678",
            "fails Luhn, kept"
        );
    }

    #[test]
    fn passwords() {
        assert_eq!(
            redact("login password=abc123 ok").0,
            "login password=[PASSWORD] ok"
        );
        assert_eq!(redact("Password: hunter2").0, "Password: [PASSWORD]");
    }

    #[test]
    fn phones_and_plain_numbers() {
        assert_eq!(
            redact("call 9876543210 or +919876543210").0,
            "call [PHONE] or [PHONE]"
        );
        assert_eq!(
            redact("in 2025 we sold 300 books").0,
            "in 2025 we sold 300 books"
        );
    }

    #[test]
    fn ordinary_text_untouched() {
        let s = "The meeting is at 10, room 4.";
        assert_eq!(redact(s).0, s);
        assert_eq!(redact(s).1, Report::default());
    }
}
