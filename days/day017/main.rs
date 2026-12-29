// Day 017: Methods & impl Blocks
// Methods live in an `impl` block and take `self` in one of three forms:
//   &self      read the value
//   &mut self  change the value
//   self       take ownership (consume it)

#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    pub name: String,
    pub capacity_mbps: u64,
    pub used_mbps: u64,
}

impl Link {
    /// &self: read-only.
    pub fn utilisation(&self) -> f64 {
        if self.capacity_mbps == 0 {
            return 0.0;
        }
        self.used_mbps as f64 / self.capacity_mbps as f64 * 100.0
    }

    pub fn headroom(&self) -> u64 {
        self.capacity_mbps.saturating_sub(self.used_mbps)
    }

    /// Exercise: can a new flow of `mbps` fit without passing `max_percent` utilisation?
    pub fn can_fit(&self, mbps: u64, max_percent: f64) -> bool {
        let after = (self.used_mbps + mbps) as f64 / self.capacity_mbps as f64 * 100.0;
        self.capacity_mbps > 0 && after <= max_percent
    }

    /// &mut self: change the link's state.
    pub fn add_flow(&mut self, mbps: u64) {
        self.used_mbps += mbps;
    }

    /// self: consume the link and turn it into a report line.
    pub fn into_report(self) -> String {
        format!(
            "{}: {:.1}% used, {} Mbps free",
            self.name,
            self.utilisation(),
            self.headroom()
        )
    }
}

fn main() {
    let mut uplink = Link {
        name: "uplink-1".into(),
        capacity_mbps: 10_000,
        used_mbps: 6_000,
    };
    println!("{:.1}% used", uplink.utilisation()); // auto-borrows &uplink
    println!("fit 2000 under 80%? {}", uplink.can_fit(2_000, 80.0));
    uplink.add_flow(2_000); // auto-borrows &mut uplink
    println!("fit 500 more under 80%? {}", uplink.can_fit(500, 80.0));
    let report = uplink.into_report(); // uplink moved; can't use it after this
    println!("{report}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(cap: u64, used: u64) -> Link {
        Link {
            name: "l".into(),
            capacity_mbps: cap,
            used_mbps: used,
        }
    }

    #[test]
    fn reads() {
        let l = link(1000, 250);
        assert_eq!(l.utilisation(), 25.0);
        assert_eq!(l.headroom(), 750);
    }

    #[test]
    fn fits() {
        let l = link(1000, 700);
        assert!(l.can_fit(100, 80.0));
        assert!(!l.can_fit(101, 80.0));
        assert!(!link(0, 0).can_fit(1, 80.0));
    }

    #[test]
    fn mutates_then_consumes() {
        let mut l = link(1000, 0);
        l.add_flow(500);
        assert_eq!(l.into_report(), "l: 50.0% used, 500 Mbps free");
    }
}
