// Day 015: Structs & Fields
// A struct names a group of related fields. Each field has a type. A struct owns
// its fields, so a String field is dropped along with the struct.

#[derive(Debug, Clone, PartialEq)]
pub struct User {
    pub name: String,
    pub email: String,
    pub age: u32,
    pub active: bool,
}

/// Field init shorthand: `name` instead of `name: name`.
pub fn new_user(name: &str, email: &str, age: u32) -> User {
    let name = name.to_string();
    let email = email.to_string();
    User {
        name,
        email,
        age,
        active: true,
    }
}

/// Struct update syntax: copy the rest of the fields from an existing value.
pub fn with_email(base: &User, email: &str) -> User {
    User {
        email: email.to_string(),
        ..base.clone()
    }
}

/// Exercise: deactivate every user whose name is in `names`; return how many changed.
pub fn deactivate(users: &mut [User], names: &[&str]) -> usize {
    let mut changed = 0;
    for u in users.iter_mut() {
        if names.contains(&u.name.as_str()) && u.active {
            u.active = false;
            changed += 1;
        }
    }
    changed
}

pub fn summary(u: &User) -> String {
    let state = if u.active { "active" } else { "inactive" };
    format!("{} <{}>, {} ({state})", u.name, u.email, u.age)
}

fn main() {
    let asha = new_user("Asha", "asha@example.com", 29);
    let moved = with_email(&asha, "asha.rao@example.com");
    println!("{}", summary(&asha));
    println!("{}", summary(&moved));

    let mut users = vec![asha, new_user("Ravi", "ravi@example.com", 34)];
    let n = deactivate(&mut users, &["Ravi"]);
    println!("{n} deactivated");
    println!("{users:#?}"); // pretty Debug output, from #[derive(Debug)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_and_updates() {
        let u = new_user("Asha", "a@x.com", 29);
        assert!(u.active);
        let v = with_email(&u, "b@x.com");
        assert_eq!(v.email, "b@x.com");
        assert_eq!(v.name, "Asha");
        assert_eq!(summary(&v), "Asha <b@x.com>, 29 (active)");
    }

    #[test]
    fn deactivates_once() {
        let mut users = vec![new_user("a", "a@x", 1), new_user("b", "b@x", 2)];
        assert_eq!(deactivate(&mut users, &["b", "zz"]), 1);
        assert!(!users[1].active);
        assert_eq!(deactivate(&mut users, &["b"]), 0);
    }
}
