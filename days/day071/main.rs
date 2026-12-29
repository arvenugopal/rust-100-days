// Day 071: Prompt templates
// Fill {{name}} gaps from a map in one pass (so values are never re-scanned),
// report missing names, and build typed chat messages.
use std::collections::HashMap;

pub const ORDER_REPLY: &str =
    "Hello {{name|there}}, your order {{order_id}} will arrive on {{date}}. Thank you for shopping with {{shop}}.";

/// Names used in the template, in order, without repeats. Defaults are dropped.
pub fn placeholders(template: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else { break };
        let name = after[..end]
            .split('|')
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        if !name.is_empty() && !out.contains(&name) {
            out.push(name);
        }
        rest = &after[end + 2..];
    }
    out
}

/// Replaces every {{name}} or {{name|default}} in one pass over the template.
pub fn render(template: &str, values: &HashMap<&str, String>) -> Result<String, String> {
    let mut out = String::with_capacity(template.len());
    let mut missing = Vec::new();
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            return Err("a '{{' is never closed".into());
        };
        let inner = &after[..end];
        let (name, default) = match inner.split_once('|') {
            Some((n, d)) => (n.trim(), Some(d)),
            None => (inner.trim(), None),
        };
        match (values.get(name), default) {
            (Some(v), _) => out.push_str(v), // the value is copied, never scanned
            (None, Some(d)) => out.push_str(d),
            (None, None) => missing.push(name.to_string()),
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    if missing.is_empty() {
        Ok(out)
    } else {
        Err(format!("missing values: {}", missing.join(", ")))
    }
}

/// Values that were given but never used: usually a typo.
pub fn unused<'a>(template: &str, values: &'a HashMap<&str, String>) -> Vec<&'a str> {
    let needed = placeholders(template);
    let mut extra: Vec<&str> = values
        .keys()
        .copied()
        .filter(|k| !needed.iter().any(|n| n == k))
        .collect();
    extra.sort();
    extra
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Role {
    System,
    User,
    Assistant,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub role: Role,
    pub content: String,
}

pub fn support_prompt(question: &str, order_id: &str, status: &str) -> Vec<Message> {
    let mut v = HashMap::new();
    v.insert("order_id", order_id.to_string());
    v.insert("status", status.to_string());
    let system = render(
        "You answer questions about order {{order_id}}. Its status is: {{status}}. Be brief and polite.",
        &v,
    )
    .expect("template and values are fixed here");
    vec![
        Message {
            role: Role::System,
            content: system,
        },
        Message {
            role: Role::User,
            content: question.to_string(),
        },
    ]
}

fn main() {
    println!("needs: {:?}", placeholders(ORDER_REPLY));
    let mut values = HashMap::new();
    values.insert("order_id", "A-1001".to_string());
    values.insert("date", "Friday".to_string());
    values.insert("shop", "Corner Books".to_string());
    values.insert("nmae", "Asha".to_string()); // typo
    println!("{}", render(ORDER_REPLY, &values).unwrap());
    println!("unused values: {:?}", unused(ORDER_REPLY, &values));

    values.remove("date");
    println!("{:?}", render(ORDER_REPLY, &values));

    for m in support_prompt("Where is my parcel?", "A-1001", "shipped on Monday") {
        println!("{:?}: {}", m.role, m.content);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vals(pairs: &[(&'static str, &str)]) -> HashMap<&'static str, String> {
        pairs.iter().map(|(k, v)| (*k, v.to_string())).collect()
    }

    #[test]
    fn fills_all_gaps() {
        let r = render(
            "{{a}} and {{ b }} and {{a}}",
            &vals(&[("a", "x"), ("b", "y")]),
        );
        assert_eq!(r, Ok("x and y and x".to_string()));
    }

    #[test]
    fn reports_every_missing_name() {
        assert_eq!(
            render("{{a}} {{b}} {{c}}", &vals(&[("b", "1")])),
            Err("missing values: a, c".to_string())
        );
        assert!(render("{{open", &vals(&[])).is_err());
    }

    #[test]
    fn values_are_not_rescanned() {
        let r = render(
            "Note: {{text}}",
            &vals(&[("text", "{{secret}}"), ("secret", "LEAK")]),
        );
        assert_eq!(r.unwrap(), "Note: {{secret}}");
    }

    #[test]
    fn defaults_and_placeholders() {
        assert_eq!(
            render("Hi {{name|there}}!", &vals(&[])).unwrap(),
            "Hi there!"
        );
        assert_eq!(
            render("Hi {{name|there}}!", &vals(&[("name", "Ravi")])).unwrap(),
            "Hi Ravi!"
        );
        assert_eq!(
            placeholders(ORDER_REPLY),
            vec!["name", "order_id", "date", "shop"]
        );
    }

    #[test]
    fn unused_values_found() {
        assert_eq!(
            unused("{{a}}", &vals(&[("a", "1"), ("zz", "2"), ("b", "3")])),
            vec!["b", "zz"]
        );
    }

    #[test]
    fn support_messages() {
        let m = support_prompt("hi", "B-7", "packed");
        assert_eq!(m.len(), 2);
        assert_eq!(m[0].role, Role::System);
        assert!(m[0].content.contains("B-7") && m[0].content.contains("packed"));
    }
}
