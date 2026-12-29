// Day 059: State machine pattern
// Way 1: an enum plus one match on (state, event) that lists every legal move.
// Way 2 (typestate): one type per state, so illegal moves do not compile.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum State {
    Draft,
    Placed,
    Paid,
    Shipped,
    Delivered,
    Cancelled,
    Refunded, // exercise
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Place,
    Pay,
    Ship,
    Deliver,
    Cancel,
    Refund, // exercise
}

#[derive(Debug)]
pub struct Order {
    pub id: u32,
    pub state: State,
    pub history: Vec<(State, Event, State)>,
}

impl Order {
    pub fn new(id: u32) -> Self {
        Order {
            id,
            state: State::Draft,
            history: Vec::new(),
        }
    }

    /// The one place that knows which moves are allowed.
    pub fn next_state(state: State, event: Event) -> Option<State> {
        use Event::*;
        use State::*;
        match (state, event) {
            (Draft, Place) => Some(Placed),
            (Placed, Pay) => Some(Paid),
            (Paid, Ship) => Some(Shipped),
            (Shipped, Deliver) => Some(Delivered),
            (Draft | Placed | Paid, Cancel) => Some(Cancelled),
            (Delivered, Refund) => Some(Refunded),
            _ => None,
        }
    }

    pub fn apply(&mut self, event: Event) -> Result<State, String> {
        let next = Self::next_state(self.state, event).ok_or(format!(
            "order {}: can't {event:?} when {:?}",
            self.id, self.state
        ))?;
        self.history.push((self.state, event, next));
        self.state = next;
        Ok(next)
    }
}

/// Typestate: each state is a type; moves consume the old state.
pub mod typestate {
    pub struct Draft {
        pub items: Vec<String>,
    }
    pub struct Placed {
        pub items: Vec<String>,
    }
    pub struct Paid {
        pub items: Vec<String>,
        pub amount_cents: u32,
    }
    pub struct Shipped {
        pub tracking: String,
    }

    impl Draft {
        pub fn place(self) -> Placed {
            Placed { items: self.items }
        }
    }
    impl Placed {
        pub fn pay(self, amount_cents: u32) -> Paid {
            Paid {
                items: self.items,
                amount_cents,
            }
        }
        pub fn cancel(self) -> String {
            format!("cancelled {} items", self.items.len())
        }
    }
    impl Paid {
        pub fn ship(self, tracking: &str) -> Shipped {
            Shipped {
                tracking: tracking.to_string(),
            }
        }
    }
    // Shipped has no cancel(): cancelling after shipping can't even be written.
}

fn main() {
    let mut order = Order::new(42);
    for e in [Event::Place, Event::Pay, Event::Cancel] {
        println!("{e:?} -> {:?}", order.apply(e));
    }

    let mut other = Order::new(43);
    for e in [
        Event::Place,
        Event::Pay,
        Event::Ship,
        Event::Cancel,
        Event::Deliver,
        Event::Refund,
    ] {
        println!("{e:?} -> {:?}", other.apply(e));
    }
    println!("history: {} moves", other.history.len());

    use typestate::*;
    let draft = Draft {
        items: vec!["pen".into(), "ink".into()],
    };
    let shipped = draft.place().pay(570).ship("TRK123");
    println!("typestate order shipped with {}", shipped.tracking);
    // shipped.cancel(); // does not compile: no method `cancel` on `Shipped`
    let placed = Draft {
        items: vec!["cup".into()],
    }
    .place();
    println!("{}", placed.cancel());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path() {
        let mut o = Order::new(1);
        for e in [Event::Place, Event::Pay, Event::Ship, Event::Deliver] {
            o.apply(e).unwrap();
        }
        assert_eq!(o.state, State::Delivered);
        assert_eq!(o.history.len(), 4);
    }

    #[test]
    fn cancel_only_before_shipping() {
        let mut o = Order::new(2);
        o.apply(Event::Place).unwrap();
        assert_eq!(o.apply(Event::Cancel), Ok(State::Cancelled));

        let mut s = Order::new(3);
        for e in [Event::Place, Event::Pay, Event::Ship] {
            s.apply(e).unwrap();
        }
        assert_eq!(
            s.apply(Event::Cancel),
            Err("order 3: can't Cancel when Shipped".to_string())
        );
        assert_eq!(s.state, State::Shipped, "a rejected move changes nothing");
    }

    #[test]
    fn cannot_skip_steps() {
        let mut o = Order::new(4);
        assert!(o.apply(Event::Pay).is_err());
        assert!(o.history.is_empty());
    }

    #[test]
    fn refund_only_after_delivery() {
        let mut o = Order::new(5);
        for e in [Event::Place, Event::Pay] {
            o.apply(e).unwrap();
        }
        assert!(o.apply(Event::Refund).is_err());
        for e in [Event::Ship, Event::Deliver, Event::Refund] {
            o.apply(e).unwrap();
        }
        assert_eq!(o.state, State::Refunded);
    }

    #[test]
    fn typestate_chain() {
        let paid = typestate::Draft {
            items: vec!["a".into()],
        }
        .place()
        .pay(100);
        assert_eq!((paid.items.len(), paid.amount_cents), (1, 100));
        assert_eq!(paid.ship("T1").tracking, "T1");
    }
}
