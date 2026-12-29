// Day 034: Traits & Implementations
// A trait names behaviour that several types share, like an interface. A type
// implements it with `impl Trait for Type`. Code can then work with "anything that
// implements Trait", through generics or `dyn Trait`.

use std::fmt;

pub trait HealthCheck {
    fn name(&self) -> String;
    /// Returns Ok(detail) when healthy, Err(reason) when not.
    fn check(&self) -> Result<String, String>;
}

pub struct TcpCheck {
    pub host: String,
    pub port: u16,
    pub reachable: bool, // stands in for a real connect() in this lesson
}

pub struct DiskCheck {
    pub mount: String,
    pub used_percent: u8,
    pub limit: u8,
}

impl HealthCheck for TcpCheck {
    fn name(&self) -> String {
        format!("tcp {}:{}", self.host, self.port)
    }
    fn check(&self) -> Result<String, String> {
        if self.reachable {
            Ok("connected".into())
        } else {
            Err("connection refused".into())
        }
    }
}

impl HealthCheck for DiskCheck {
    fn name(&self) -> String {
        format!("disk {}", self.mount)
    }
    fn check(&self) -> Result<String, String> {
        if self.used_percent < self.limit {
            Ok(format!("{}% used", self.used_percent))
        } else {
            Err(format!(
                "{}% used, limit {}%",
                self.used_percent, self.limit
            ))
        }
    }
}

/// Implementing a standard trait: Display makes `{}` work.
impl fmt::Display for DiskCheck {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}%", self.mount, self.used_percent)
    }
}

/// Run a mixed list of checks through `dyn HealthCheck`.
pub fn run_all(checks: &[Box<dyn HealthCheck>]) -> Vec<String> {
    checks
        .iter()
        .map(|c| match c.check() {
            Ok(d) => format!("OK   {}: {d}", c.name()),
            Err(e) => format!("FAIL {}: {e}", c.name()),
        })
        .collect()
}

/// Exercise: a third check type. HttpCheck is healthy when the status is 2xx.
pub struct HttpCheck {
    pub url: String,
    pub status: u16,
}

impl HealthCheck for HttpCheck {
    fn name(&self) -> String {
        format!("http {}", self.url)
    }
    fn check(&self) -> Result<String, String> {
        if (200..300).contains(&self.status) {
            Ok(format!("status {}", self.status))
        } else {
            Err(format!("status {}", self.status))
        }
    }
}

fn main() {
    let checks: Vec<Box<dyn HealthCheck>> = vec![
        Box::new(TcpCheck {
            host: "db".into(),
            port: 5432,
            reachable: true,
        }),
        Box::new(DiskCheck {
            mount: "/var".into(),
            used_percent: 93,
            limit: 90,
        }),
        Box::new(HttpCheck {
            url: "https://api.internal/health".into(),
            status: 503,
        }),
    ];
    for line in run_all(&checks) {
        println!("{line}");
    }
    let d = DiskCheck {
        mount: "/".into(),
        used_percent: 40,
        limit: 90,
    };
    println!("{d}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_mixed_checks() {
        let checks: Vec<Box<dyn HealthCheck>> = vec![
            Box::new(TcpCheck {
                host: "a".into(),
                port: 1,
                reachable: false,
            }),
            Box::new(HttpCheck {
                url: "u".into(),
                status: 204,
            }),
        ];
        assert_eq!(
            run_all(&checks),
            vec![
                "FAIL tcp a:1: connection refused",
                "OK   http u: status 204"
            ]
        );
    }

    #[test]
    fn disk_and_display() {
        let d = DiskCheck {
            mount: "/".into(),
            used_percent: 95,
            limit: 90,
        };
        assert!(d.check().is_err());
        assert_eq!(d.to_string(), "/ at 95%");
    }
}
