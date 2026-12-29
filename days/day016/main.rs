// Day 016: Tuple Structs & Unit Structs
// A tuple struct is a named tuple: `struct Port(u16);`. Wrapping a plain number
// in its own type stops you mixing up values that share a representation.
// A unit struct has no fields at all and is used as a marker.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Port(pub u16);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VlanId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Celsius(pub f64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fahrenheit(pub f64);

/// Unit struct: a marker with no data.
#[derive(Debug)]
pub struct DryRun;

/// Takes a Port, so passing a VlanId by mistake is a compile error.
pub fn is_well_known(port: Port) -> bool {
    port.0 < 1024
}

pub fn valid_vlan(v: VlanId) -> bool {
    (1..=4094).contains(&v.0)
}

/// Exercise: convert between the two temperature types (rack inlet sensors report both).
pub fn to_fahrenheit(c: Celsius) -> Fahrenheit {
    Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
}

pub fn to_celsius(f: Fahrenheit) -> Celsius {
    Celsius((f.0 - 32.0) * 5.0 / 9.0)
}

pub fn apply_change(change: &str, _mode: DryRun) -> String {
    format!("would apply: {change}")
}

fn main() {
    let ssh = Port(22);
    let vlan = VlanId(22);
    println!("{ssh:?} well known: {}", is_well_known(ssh));
    println!("{vlan:?} valid: {}", valid_vlan(vlan));
    // is_well_known(vlan); // error[E0308]: expected `Port`, found `VlanId`

    let Port(raw) = ssh; // destructure to get the inner value
    println!("raw port number {raw}");

    let inlet = Celsius(27.0);
    println!("{inlet:?} = {:?}", to_fahrenheit(inlet));
    println!("{}", apply_change("shutdown eth3", DryRun));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ports_and_vlans() {
        assert!(is_well_known(Port(443)));
        assert!(!is_well_known(Port(8443)));
        assert!(valid_vlan(VlanId(100)));
        assert!(!valid_vlan(VlanId(0)));
        assert!(!valid_vlan(VlanId(4095)));
    }

    #[test]
    fn temperatures_round_trip() {
        assert_eq!(to_fahrenheit(Celsius(100.0)), Fahrenheit(212.0));
        assert_eq!(to_celsius(Fahrenheit(32.0)), Celsius(0.0));
        let back = to_celsius(to_fahrenheit(Celsius(27.0)));
        assert!((back.0 - 27.0).abs() < 1e-9);
    }

    #[test]
    fn dry_run_marker() {
        assert_eq!(apply_change("x", DryRun), "would apply: x");
    }
}
