// Day 058: Builder pattern
// A builder collects optional settings one call at a time, then build() checks
// them and returns the finished value (or an error). Setters chain because
// each one takes self and returns Self.

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Priority {
    Low,
    #[default]
    Normal,
    High,
}

#[derive(Debug, PartialEq)]
pub struct Email {
    to: Vec<String>,
    cc: Vec<String>,
    subject: String,
    body: String,
    priority: Priority,
    attachments: Vec<String>,
}

impl Email {
    /// The subject is required, so it goes in here and can't be forgotten.
    pub fn builder(subject: &str) -> EmailBuilder {
        EmailBuilder {
            subject: subject.to_string(),
            ..Default::default()
        }
    }

    pub fn summary(&self) -> String {
        format!(
            "[{:?}] {} -> {} (cc {}, {} attachments, {} chars)",
            self.priority,
            self.subject,
            self.to.join(", "),
            self.cc.len(),
            self.attachments.len(),
            self.body.len()
        )
    }
}

#[derive(Debug, Default)]
pub struct EmailBuilder {
    to: Vec<String>,
    cc: Vec<String>,
    subject: String,
    body: String,
    priority: Priority,
    attachments: Vec<String>,
}

impl EmailBuilder {
    pub fn to(mut self, address: &str) -> Self {
        self.to.push(address.to_string());
        self
    }
    pub fn cc(mut self, address: &str) -> Self {
        self.cc.push(address.to_string());
        self
    }
    pub fn body(mut self, text: &str) -> Self {
        self.body = text.to_string();
        self
    }
    pub fn priority(mut self, p: Priority) -> Self {
        self.priority = p;
        self
    }
    /// Exercise: can be called several times.
    pub fn attachment(mut self, name: &str) -> Self {
        self.attachments.push(name.to_string());
        self
    }

    pub fn build(self) -> Result<Email, String> {
        if self.subject.trim().is_empty() {
            return Err("subject is empty".into());
        }
        if self.to.is_empty() {
            return Err("at least one recipient is needed".into());
        }
        if let Some(bad) = self.to.iter().chain(&self.cc).find(|a| !a.contains('@')) {
            return Err(format!("not an email address: {bad}"));
        }
        if self.attachments.len() > 3 {
            return Err(format!(
                "at most 3 attachments, got {}",
                self.attachments.len()
            ));
        }
        Ok(Email {
            to: self.to,
            cc: self.cc,
            subject: self.subject,
            body: self.body,
            priority: self.priority,
            attachments: self.attachments,
        })
    }
}

fn main() {
    let mail = Email::builder("Team lunch on Friday")
        .to("asha@example.com")
        .to("ravi@example.com")
        .cc("lead@example.com")
        .body("Table booked for 1 pm.")
        .priority(Priority::High)
        .build();
    match &mail {
        Ok(m) => println!("{}", m.summary()),
        Err(e) => println!("error: {e}"),
    }

    let quick = Email::builder("hi").to("mo@example.com").build().unwrap();
    println!("{}", quick.summary());

    println!("{:?}", Email::builder("no one").build());
    println!(
        "{:?}",
        Email::builder("typo").to("asha.example.com").build()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_fill_in() {
        let m = Email::builder("s").to("a@b.c").build().unwrap();
        assert_eq!(m.priority, Priority::Normal);
        assert!(m.cc.is_empty() && m.body.is_empty());
    }

    #[test]
    fn chained_settings() {
        let m = Email::builder("s")
            .to("a@b.c")
            .cc("c@d.e")
            .priority(Priority::Low)
            .body("hello")
            .build()
            .unwrap();
        assert_eq!(
            m.summary(),
            "[Low] s -> a@b.c (cc 1, 0 attachments, 5 chars)"
        );
    }

    #[test]
    fn build_checks_everything() {
        assert_eq!(
            Email::builder(" ").to("a@b.c").build().unwrap_err(),
            "subject is empty"
        );
        assert_eq!(
            Email::builder("s").build().unwrap_err(),
            "at least one recipient is needed"
        );
        assert_eq!(
            Email::builder("s")
                .to("a@b.c")
                .cc("nope")
                .build()
                .unwrap_err(),
            "not an email address: nope"
        );
    }

    #[test]
    fn attachments_limit() {
        let ok = Email::builder("s")
            .to("a@b.c")
            .attachment("1.pdf")
            .attachment("2.pdf")
            .build();
        assert_eq!(ok.unwrap().attachments.len(), 2);
        let too_many = (0..4).fold(Email::builder("s").to("a@b.c"), |b, i| {
            b.attachment(&format!("{i}.png"))
        });
        assert_eq!(
            too_many.build().unwrap_err(),
            "at most 3 attachments, got 4"
        );
    }
}
