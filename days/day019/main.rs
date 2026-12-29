// Day 019: Enums & Variants
// An enum is a type that is exactly one of several variants. Variants can carry
// data: none, a tuple, or named fields. Option<T> is an enum: Some(T) or None.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Protocol {
    Tcp,
    Udp,
    Icmp,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    LinkUp { iface: String },
    LinkDown { iface: String, reason: String },
    Latency(u32), // tuple-style variant
    Heartbeat,    // no data
}

impl Protocol {
    pub fn number(self) -> u8 {
        match self {
            Protocol::Tcp => 6,
            Protocol::Udp => 17,
            Protocol::Icmp => 1,
        }
    }
}

impl Event {
    pub fn summary(&self) -> String {
        match self {
            Event::LinkUp { iface } => format!("{iface} up"),
            Event::LinkDown { iface, reason } => format!("{iface} down ({reason})"),
            Event::Latency(ms) => format!("latency {ms} ms"),
            Event::Heartbeat => "heartbeat".to_string(),
        }
    }
}

/// Exercise: parse a CLI command into an enum. Unknown input becomes Command::Unknown.
#[derive(Debug, PartialEq)]
pub enum Command {
    Ping(String),
    Show(String),
    Reload,
    Unknown(String),
}

pub fn parse_command(line: &str) -> Command {
    let line = line.trim();
    match line.split_once(' ') {
        Some(("ping", host)) => Command::Ping(host.trim().to_string()),
        Some(("show", what)) => Command::Show(what.trim().to_string()),
        None if line == "reload" => Command::Reload,
        _ => Command::Unknown(line.to_string()),
    }
}

/// Option<T> is an enum too: a port lookup that may find nothing.
pub fn default_port(service: &str) -> Option<u16> {
    match service {
        "ssh" => Some(22),
        "https" => Some(443),
        _ => None,
    }
}

fn main() {
    println!("TCP is IP protocol {}", Protocol::Tcp.number());
    let events = vec![
        Event::LinkUp {
            iface: "eth0".into(),
        },
        Event::LinkDown {
            iface: "eth1".into(),
            reason: "LOS".into(),
        },
        Event::Latency(42),
        Event::Heartbeat,
    ];
    for e in &events {
        println!("{}", e.summary());
    }
    for line in ["ping 10.0.0.1", "show version", "reload", "format c:"] {
        println!("{line:?} -> {:?}", parse_command(line));
    }
    println!(
        "ssh {:?}, gopher {:?}",
        default_port("ssh"),
        default_port("gopher")
    );
    println!(
        "UDP {:?}, ICMP {:?}",
        Protocol::Udp.number(),
        Protocol::Icmp
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_numbers() {
        assert_eq!(Protocol::Tcp.number(), 6);
        assert_eq!(Protocol::Udp.number(), 17);
        assert_eq!(Protocol::Icmp.number(), 1);
    }

    #[test]
    fn summaries() {
        let e = Event::LinkDown {
            iface: "eth1".into(),
            reason: "LOS".into(),
        };
        assert_eq!(e.summary(), "eth1 down (LOS)");
        assert_eq!(Event::Heartbeat.summary(), "heartbeat");
    }

    #[test]
    fn commands() {
        assert_eq!(
            parse_command("ping 8.8.8.8"),
            Command::Ping("8.8.8.8".into())
        );
        assert_eq!(
            parse_command(" show ip route "),
            Command::Show("ip route".into())
        );
        assert_eq!(parse_command("reload"), Command::Reload);
        assert_eq!(parse_command("rm -rf"), Command::Unknown("rm -rf".into()));
    }

    #[test]
    fn options() {
        assert_eq!(default_port("https"), Some(443));
        assert_eq!(default_port("gopher"), None);
    }
}
