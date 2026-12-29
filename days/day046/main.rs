// Day 046: Box<T>
// Box puts a value on the heap and owns it. It makes recursive types possible
// (they would otherwise have infinite size) and holds trait objects.

/// An arithmetic expression tree, such as (2 + 3) * 4.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Neg(Box<Expr>), // exercise
}

use Expr::*;

pub fn num(n: i64) -> Box<Expr> {
    Box::new(Num(n))
}

pub fn eval(e: &Expr) -> i64 {
    match e {
        Num(n) => *n,
        Add(a, b) => eval(a) + eval(b),
        Mul(a, b) => eval(a) * eval(b),
        Neg(a) => -eval(a),
    }
}

pub fn show(e: &Expr) -> String {
    match e {
        Num(n) => n.to_string(),
        Add(a, b) => format!("({} + {})", show(a), show(b)),
        Mul(a, b) => format!("({} * {})", show(a), show(b)),
        Neg(a) => format!("-{}", show(a)),
    }
}

pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> &str;
}

pub struct Circle(pub f64);
pub struct Square(pub f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
    fn name(&self) -> &str {
        "circle"
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
    fn name(&self) -> &str {
        "square"
    }
}

/// Works on any mix of shapes because each one is a Box<dyn Shape>.
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

fn main() {
    let big = Box::new([0u8; 1024]); // 1 KB on the heap, one pointer on the stack
    println!("boxed array length: {}", big.len());

    let e = Mul(Box::new(Add(num(2), num(3))), num(4));
    println!("{} = {}", show(&e), eval(&e));

    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.0)), Box::new(Square(2.0))];
    for s in &shapes {
        println!("{} area {:.2}", s.name(), s.area());
    }
    println!("total area {:.2}", total_area(&shapes));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_nested_expression() {
        let e = Mul(Box::new(Add(num(2), num(3))), num(4));
        assert_eq!(eval(&e), 20);
        assert_eq!(show(&e), "((2 + 3) * 4)");
    }

    #[test]
    fn negation() {
        let e = Neg(Box::new(Add(num(2), num(3))));
        assert_eq!(eval(&e), -5);
        assert_eq!(show(&e), "-(2 + 3)");
    }

    #[test]
    fn mixed_shapes() {
        let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(2.0)), Box::new(Square(3.0))];
        assert_eq!(total_area(&shapes), 13.0);
        assert!((Circle(2.0).area() - 12.566).abs() < 1e-3);
    }
}
