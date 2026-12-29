// Day 027: Custom Error Enums
// One enum lists every way an operation can fail, each variant carrying the details.
// Implement Display for people, std::error::Error so it fits the ecosystem, and From
// for each lower-level error so `?` converts automatically.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
pub enum DeployError {
    InvalidReplicas(ParseIntError),
    QuotaExceeded { requested: u32, limit: u32 },
    ForbiddenRegion(String),
}

impl fmt::Display for DeployError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeployError::InvalidReplicas(e) => write!(f, "replicas is not a number ({e})"),
            DeployError::QuotaExceeded { requested, limit } => {
                write!(f, "asked for {requested} replicas, quota is {limit}")
            }
            DeployError::ForbiddenRegion(r) => write!(f, "region {r} is not allowed"),
        }
    }
}

impl Error for DeployError {
    /// The underlying cause, if there is one.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            DeployError::InvalidReplicas(e) => Some(e),
            _ => None,
        }
    }
}

impl From<ParseIntError> for DeployError {
    fn from(e: ParseIntError) -> Self {
        DeployError::InvalidReplicas(e)
    }
}

pub const ALLOWED_REGIONS: &[&str] = &["ap-southeast-1", "ap-south-1"];

/// Validate a deployment request.
pub fn plan(region: &str, replicas: &str, quota: u32) -> Result<String, DeployError> {
    if !ALLOWED_REGIONS.contains(&region) {
        return Err(DeployError::ForbiddenRegion(region.to_string()));
    }
    let n: u32 = replicas.trim().parse()?;
    if n > quota {
        return Err(DeployError::QuotaExceeded {
            requested: n,
            limit: quota,
        });
    }
    Ok(format!("deploy {n} replicas to {region}"))
}

/// Exercise: say whether an error is worth retrying. Only quota errors might clear later.
pub fn is_retryable(e: &DeployError) -> bool {
    matches!(e, DeployError::QuotaExceeded { .. })
}

/// Box<dyn Error> accepts any error type: handy in main and quick tools.
pub fn run(region: &str, replicas: &str) -> Result<String, Box<dyn Error>> {
    let plan = plan(region, replicas, 10)?;
    Ok(plan)
}

fn main() {
    for (r, n) in [
        ("ap-southeast-1", "3"),
        ("us-east-1", "3"),
        ("ap-south-1", "50"),
        ("ap-south-1", "three"),
    ] {
        match plan(r, n, 10) {
            Ok(p) => println!("ok: {p}"),
            Err(e) => {
                println!("error: {e} (retry: {})", is_retryable(&e));
                if let Some(cause) = e.source() {
                    println!("  caused by: {cause}");
                }
            }
        }
    }
    println!("{:?}", run("ap-south-1", "2").map_err(|e| e.to_string()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path() {
        assert_eq!(
            plan("ap-south-1", "2", 10).unwrap(),
            "deploy 2 replicas to ap-south-1"
        );
    }

    #[test]
    fn each_error() {
        assert!(matches!(
            plan("eu-west-1", "1", 10),
            Err(DeployError::ForbiddenRegion(_))
        ));
        let e = plan("ap-south-1", "11", 10).unwrap_err();
        assert_eq!(e.to_string(), "asked for 11 replicas, quota is 10");
        assert!(is_retryable(&e));
        let e = plan("ap-south-1", "x", 10).unwrap_err();
        assert!(e.source().is_some());
        assert!(!is_retryable(&e));
    }

    #[test]
    fn boxed() {
        assert!(run("nowhere", "1").is_err());
    }
}
