// Day 007: If/Else Expressions
// `if` is an expression: it produces a value, so both branches must return the same type.
// Conditions must be bool; Rust never treats 0 or "" as false.

/// Label a round-trip time in milliseconds.
pub fn latency_label(rtt_ms: u32) -> &'static str {
    if rtt_ms < 20 {
        "good"
    } else if rtt_ms < 100 {
        "fair"
    } else {
        "poor"
    }
}

/// `if` used as a value inside `let`: both branches give a &str.
pub fn alert_action(error_rate: f64, threshold: f64) -> String {
    let action = if error_rate > threshold {
        "page on-call"
    } else {
        "log only"
    };
    format!("error rate {:.1}%: {action}", error_rate * 100.0)
}

/// Exercise: classify an HTTP status code.
pub fn http_class(status: u16) -> &'static str {
    if (200..300).contains(&status) {
        "success"
    } else if (300..400).contains(&status) {
        "redirect"
    } else if (400..500).contains(&status) {
        "client error"
    } else if (500..600).contains(&status) {
        "server error"
    } else {
        "unknown"
    }
}

fn main() {
    for rtt in [5, 45, 250] {
        println!("{rtt} ms -> {}", latency_label(rtt));
    }
    println!("{}", alert_action(0.02, 0.01));
    for code in [200, 301, 404, 503, 42] {
        println!("{code} -> {}", http_class(code));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latency() {
        assert_eq!(latency_label(19), "good");
        assert_eq!(latency_label(20), "fair");
        assert_eq!(latency_label(100), "poor");
    }

    #[test]
    fn alerts() {
        assert_eq!(alert_action(0.02, 0.01), "error rate 2.0%: page on-call");
        assert_eq!(alert_action(0.01, 0.01), "error rate 1.0%: log only");
    }

    #[test]
    fn http_classes() {
        assert_eq!(http_class(204), "success");
        assert_eq!(http_class(302), "redirect");
        assert_eq!(http_class(429), "client error");
        assert_eq!(http_class(503), "server error");
        assert_eq!(http_class(99), "unknown");
    }
}
