// Day 034: Traits & Implementations
// A trait names behaviour that several types share, like an interface. A type
// implements it with `impl Trait for Type`. Code can then work with "anything that
// implements Trait", through generics or `dyn Trait`.

use std::fmt;

pub trait Shape {
    fn name(&self) -> String;
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
}

pub struct Circle {
    pub radius: f64,
}

pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Shape for Circle {
    fn name(&self) -> String {
        format!("circle r={}", self.radius)
    }
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
    fn perimeter(&self) -> f64 {
        2.0 * std::f64::consts::PI * self.radius
    }
}

impl Shape for Rectangle {
    fn name(&self) -> String {
        format!("rectangle {}x{}", self.width, self.height)
    }
    fn area(&self) -> f64 {
        self.width * self.height
    }
    fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }
}

/// Implementing a standard trait: Display makes `{}` work.
impl fmt::Display for Rectangle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} by {}", self.width, self.height)
    }
}

/// Describe a mixed list of shapes through `dyn Shape`.
pub fn describe_all(shapes: &[Box<dyn Shape>]) -> Vec<String> {
    shapes
        .iter()
        .map(|s| format!("{}: area {:.2}", s.name(), s.area()))
        .collect()
}

/// Total area of any list of shapes.
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

/// Exercise: a third shape. A right triangle with two legs `a` and `b`.
pub struct RightTriangle {
    pub a: f64,
    pub b: f64,
}

impl Shape for RightTriangle {
    fn name(&self) -> String {
        format!("right triangle {}x{}", self.a, self.b)
    }
    fn area(&self) -> f64 {
        self.a * self.b / 2.0
    }
    fn perimeter(&self) -> f64 {
        self.a + self.b + (self.a * self.a + self.b * self.b).sqrt()
    }
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 1.0 }),
        Box::new(Rectangle {
            width: 2.0,
            height: 3.0,
        }),
        Box::new(RightTriangle { a: 3.0, b: 4.0 }),
    ];
    for line in describe_all(&shapes) {
        println!("{line}");
    }
    println!("total area {:.2}", total_area(&shapes));
    let r = Rectangle {
        width: 5.0,
        height: 2.0,
    };
    println!("{r}, perimeter {}", r.perimeter());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes_mixed_shapes() {
        let shapes: Vec<Box<dyn Shape>> = vec![
            Box::new(Rectangle {
                width: 2.0,
                height: 3.0,
            }),
            Box::new(RightTriangle { a: 3.0, b: 4.0 }),
        ];
        assert_eq!(
            describe_all(&shapes),
            vec!["rectangle 2x3: area 6.00", "right triangle 3x4: area 6.00"]
        );
        assert_eq!(total_area(&shapes), 12.0);
    }

    #[test]
    fn perimeters_and_display() {
        assert_eq!(RightTriangle { a: 3.0, b: 4.0 }.perimeter(), 12.0);
        let r = Rectangle {
            width: 5.0,
            height: 2.0,
        };
        assert_eq!(r.to_string(), "5 by 2");
        assert!((Circle { radius: 1.0 }.perimeter() - 2.0 * std::f64::consts::PI).abs() < 1e-12);
    }
}
