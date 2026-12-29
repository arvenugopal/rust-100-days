// Day 012: Mutable Borrowing (&mut T)
// `&mut T` lends a value so the borrower can change it. While a mutable borrow
// exists, nothing else may read or write that value. That rule stops data races
// at compile time.

/// Add a VLAN to the list if it isn't there yet. Returns true if it was added.
pub fn add_vlan(vlans: &mut Vec<u16>, id: u16) -> bool {
    if vlans.contains(&id) {
        return false;
    }
    vlans.push(id);
    vlans.sort();
    true
}

/// Change a number in place through a mutable reference.
pub fn bump(counter: &mut u64, by: u64) {
    *counter += by; // `*` dereferences: change the value the reference points at
}

/// Exercise: lowercase and trim every hostname in place, then remove duplicates.
pub fn normalise_all(hosts: &mut Vec<String>) {
    for h in hosts.iter_mut() {
        *h = h.trim().to_lowercase();
    }
    hosts.sort();
    hosts.dedup();
}

fn main() {
    let mut vlans = vec![10, 20];
    add_vlan(&mut vlans, 15);
    add_vlan(&mut vlans, 20); // already there
    println!("vlans {vlans:?}");

    let mut drops = 0;
    bump(&mut drops, 3);
    bump(&mut drops, 2);
    println!("drops {drops}");

    let mut hosts = vec![
        " Web-01 ".to_string(),
        "web-01".to_string(),
        "DB-01".to_string(),
    ];
    normalise_all(&mut hosts);
    println!("hosts {hosts:?}");

    // let r1 = &mut hosts;
    // let r2 = &mut hosts; // error[E0499]: cannot borrow `hosts` as mutable more than once
    // r1.push("x".into());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_unique_sorted_vlans() {
        let mut v = vec![10, 20];
        assert!(add_vlan(&mut v, 15));
        assert!(!add_vlan(&mut v, 20));
        assert_eq!(v, vec![10, 15, 20]);
    }

    #[test]
    fn bumps_in_place() {
        let mut c = 1;
        bump(&mut c, 4);
        assert_eq!(c, 5);
    }

    #[test]
    fn normalises_in_place() {
        let mut h = vec![" Web-01 ".to_string(), "web-01".into(), "DB-01".into()];
        normalise_all(&mut h);
        assert_eq!(h, vec!["db-01", "web-01"]);
    }
}
