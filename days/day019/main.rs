// Day 019: Enums & Variants
// An enum is a type that is exactly one of several variants. Variants can carry
// data: none, a tuple, or named fields. Option<T> is an enum: Some(T) or None.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Square(f64), // tuple-style variant
    Point,       // no data
}

impl Direction {
    pub fn turn_right(self) -> Direction {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }
}

impl Shape {
    pub fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
            Shape::Rectangle { width, height } => width * height,
            Shape::Square(side) => side * side,
            Shape::Point => 0.0,
        }
    }
}

/// Exercise: parse a to-do command into an enum. Unknown input becomes Command::Unknown.
#[derive(Debug, PartialEq)]
pub enum Command {
    Add(String),
    Done(u32),
    List,
    Unknown(String),
}

pub fn parse_command(line: &str) -> Command {
    let line = line.trim();
    match line.split_once(' ') {
        Some(("add", item)) => Command::Add(item.trim().to_string()),
        Some(("done", n)) => match n.trim().parse() {
            Ok(id) => Command::Done(id),
            Err(_) => Command::Unknown(line.to_string()),
        },
        None if line == "list" => Command::List,
        _ => Command::Unknown(line.to_string()),
    }
}

/// Option<T> is an enum too: a price lookup that may find nothing.
pub fn price_of(item: &str) -> Option<u32> {
    match item {
        "tea" => Some(20),
        "coffee" => Some(35),
        _ => None,
    }
}

fn main() {
    let mut facing = Direction::North;
    for _ in 0..3 {
        facing = facing.turn_right();
    }
    println!("after three right turns: {facing:?}");

    let shapes = vec![
        Shape::Circle { radius: 1.0 },
        Shape::Rectangle {
            width: 2.0,
            height: 3.0,
        },
        Shape::Square(4.0),
        Shape::Point,
    ];
    for s in &shapes {
        println!("{s:?} area {:.2}", s.area());
    }
    for line in ["add buy milk", "done 2", "list", "dance"] {
        println!("{line:?} -> {:?}", parse_command(line));
    }
    println!("tea {:?}, juice {:?}", price_of("tea"), price_of("juice"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turning() {
        assert_eq!(Direction::West.turn_right(), Direction::North);
    }

    #[test]
    fn areas() {
        assert_eq!(Shape::Square(3.0).area(), 9.0);
        assert_eq!(
            Shape::Rectangle {
                width: 2.0,
                height: 5.0
            }
            .area(),
            10.0
        );
        assert!((Shape::Circle { radius: 1.0 }.area() - std::f64::consts::PI).abs() < 1e-12);
        assert_eq!(Shape::Point.area(), 0.0);
    }

    #[test]
    fn commands() {
        assert_eq!(
            parse_command("add buy milk"),
            Command::Add("buy milk".into())
        );
        assert_eq!(parse_command(" done 2 "), Command::Done(2));
        assert_eq!(
            parse_command("done two"),
            Command::Unknown("done two".into())
        );
        assert_eq!(parse_command("list"), Command::List);
        assert_eq!(parse_command("dance"), Command::Unknown("dance".into()));
    }

    #[test]
    fn options() {
        assert_eq!(price_of("coffee"), Some(35));
        assert_eq!(price_of("juice"), None);
    }
}
