// Day 020: Match & Exhaustiveness
// `match` compares a value against patterns, top to bottom, and runs the first
// arm that fits. It must cover every possible value, so adding an enum variant
// makes the compiler point at every match that now misses a case.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BgpState {
    Idle,
    Connect,
    OpenSent,
    Established,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BgpEvent {
    Start,
    TcpConnected,
    OpenReceived,
    Error,
}

/// Exercise: a simplified BGP session state machine. Any error drops back to Idle;
/// an event that doesn't apply leaves the state unchanged.
pub fn next_state(state: BgpState, event: BgpEvent) -> BgpState {
    use BgpEvent::*;
    use BgpState::*;
    match (state, event) {
        (_, Error) => Idle,
        (Idle, Start) => Connect,
        (Connect, TcpConnected) => OpenSent,
        (OpenSent, OpenReceived) => Established,
        (s, _) => s,
    }
}

/// Ranges, several values with |, and a binding with @.
pub fn port_class(port: u16) -> String {
    match port {
        0 => "reserved".to_string(),
        22 | 23 => "remote shell".to_string(),
        80 | 443 | 8080 => "web".to_string(),
        p @ 1..=1023 => format!("well-known ({p})"),
        1024..=49151 => "registered".to_string(),
        _ => "dynamic".to_string(),
    }
}

/// Match guards add an extra `if` condition to an arm.
pub fn cpu_alert(cpu_percent: u8, sustained_mins: u32) -> &'static str {
    match cpu_percent {
        c if c >= 95 && sustained_mins >= 5 => "page",
        c if c >= 80 => "warn",
        _ => "ok",
    }
}

fn main() {
    let mut state = BgpState::Idle;
    for event in [
        BgpEvent::Start,
        BgpEvent::TcpConnected,
        BgpEvent::OpenReceived,
    ] {
        state = next_state(state, event);
        println!("{event:?} -> {state:?}");
    }
    println!("Error -> {:?}", next_state(state, BgpEvent::Error));

    for p in [0, 22, 443, 179, 5432, 60000] {
        println!("{p}: {}", port_class(p));
    }
    println!("cpu 97% for 10 min: {}", cpu_alert(97, 10));

    // if let: a match with one interesting arm
    if let BgpState::Established = state {
        println!("session up");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path_to_established() {
        let mut s = BgpState::Idle;
        for e in [
            BgpEvent::Start,
            BgpEvent::TcpConnected,
            BgpEvent::OpenReceived,
        ] {
            s = next_state(s, e);
        }
        assert_eq!(s, BgpState::Established);
    }

    #[test]
    fn errors_and_ignored_events() {
        assert_eq!(
            next_state(BgpState::Established, BgpEvent::Error),
            BgpState::Idle
        );
        assert_eq!(
            next_state(BgpState::Idle, BgpEvent::OpenReceived),
            BgpState::Idle
        );
    }

    #[test]
    fn port_classes() {
        assert_eq!(port_class(22), "remote shell");
        assert_eq!(port_class(179), "well-known (179)");
        assert_eq!(port_class(5432), "registered");
        assert_eq!(port_class(65000), "dynamic");
    }

    #[test]
    fn guards() {
        assert_eq!(cpu_alert(97, 10), "page");
        assert_eq!(cpu_alert(97, 1), "warn");
        assert_eq!(cpu_alert(50, 60), "ok");
    }
}
