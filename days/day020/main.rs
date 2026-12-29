// Day 020: Match & Exhaustiveness
// `match` compares a value against patterns, top to bottom, and runs the first
// arm that fits. It must cover every possible value, so adding an enum variant
// makes the compiler point at every match that now misses a case.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OrderState {
    Created,
    Paid,
    Shipped,
    Delivered,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OrderEvent {
    Pay,
    Ship,
    Deliver,
    Cancel,
}

/// Exercise: an order state machine. Cancel works only before shipping; any event
/// that doesn't apply leaves the state unchanged.
pub fn next_state(state: OrderState, event: OrderEvent) -> OrderState {
    use OrderEvent::*;
    use OrderState::*;
    match (state, event) {
        (Created, Pay) => Paid,
        (Paid, Ship) => Shipped,
        (Shipped, Deliver) => Delivered,
        (Created | Paid, Cancel) => Cancelled,
        (s, _) => s,
    }
}

/// Literals, several values with |, ranges, and a binding with @.
pub fn describe(n: i32) -> String {
    match n {
        0 => "zero".to_string(),
        1 | 3 | 5 | 7 => "small odd".to_string(),
        n @ 2..=9 => format!("single digit ({n})"),
        10..=99 => "two digits".to_string(),
        i32::MIN..=-1 => "negative".to_string(),
        _ => "big".to_string(),
    }
}

/// Match guards add an extra `if` condition to an arm.
pub fn weather_advice(temp_c: i32, raining: bool) -> &'static str {
    match temp_c {
        t if t >= 35 => "stay indoors",
        _ if raining => "take an umbrella",
        t if t <= 10 => "wear a jacket",
        _ => "enjoy the day",
    }
}

fn main() {
    let mut state = OrderState::Created;
    for event in [OrderEvent::Pay, OrderEvent::Ship, OrderEvent::Deliver] {
        state = next_state(state, event);
        println!("{event:?} -> {state:?}");
    }
    println!(
        "Cancel after delivery -> {:?}",
        next_state(state, OrderEvent::Cancel)
    );

    for n in [0, 3, 8, 42, -5, 1000] {
        println!("{n}: {}", describe(n));
    }
    println!("{}", weather_advice(28, true));

    // if let: a match with one interesting arm
    if let OrderState::Delivered = state {
        println!("order complete");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path_to_delivered() {
        let mut s = OrderState::Created;
        for e in [OrderEvent::Pay, OrderEvent::Ship, OrderEvent::Deliver] {
            s = next_state(s, e);
        }
        assert_eq!(s, OrderState::Delivered);
    }

    #[test]
    fn cancel_rules() {
        assert_eq!(
            next_state(OrderState::Paid, OrderEvent::Cancel),
            OrderState::Cancelled
        );
        assert_eq!(
            next_state(OrderState::Shipped, OrderEvent::Cancel),
            OrderState::Shipped
        );
        assert_eq!(
            next_state(OrderState::Created, OrderEvent::Ship),
            OrderState::Created
        );
    }

    #[test]
    fn descriptions() {
        assert_eq!(describe(0), "zero");
        assert_eq!(describe(3), "small odd");
        assert_eq!(describe(8), "single digit (8)");
        assert_eq!(describe(-1), "negative");
        assert_eq!(describe(100), "big");
    }

    #[test]
    fn guards() {
        assert_eq!(weather_advice(38, true), "stay indoors");
        assert_eq!(weather_advice(25, true), "take an umbrella");
        assert_eq!(weather_advice(5, false), "wear a jacket");
        assert_eq!(weather_advice(25, false), "enjoy the day");
    }
}
