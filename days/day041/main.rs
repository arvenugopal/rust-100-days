// Day 041: map & filter
// map changes every item; filter keeps some of them. Both are lazy and only run
// when something (collect, sum, a for loop) asks for the values.

#[derive(Debug, Clone, PartialEq)]
pub struct Product {
    pub name: String,
    pub price_cents: u32,
    pub quantity: u32,
}

impl Product {
    pub fn new(name: &str, price_cents: u32, quantity: u32) -> Self {
        Product {
            name: name.to_string(),
            price_cents,
            quantity,
        }
    }
}

/// Every price with 18% tax added, rounded to the nearest cent.
pub fn prices_with_tax(prices: &[u32]) -> Vec<u32> {
    prices.iter().map(|p| (p * 118 + 50) / 100).collect()
}

/// Only the products that have stock left.
pub fn in_stock(products: &[Product]) -> Vec<&Product> {
    products.iter().filter(|p| p.quantity > 0).collect()
}

/// Reads numbers from text and skips anything that doesn't parse.
pub fn parse_numbers(items: &[&str]) -> Vec<i32> {
    items.iter().filter_map(|s| s.trim().parse().ok()).collect()
}

/// Exercise: names of in-stock products costing at most max_cents.
pub fn cheap_names(products: &[Product], max_cents: u32) -> Vec<String> {
    products
        .iter()
        .filter(|p| p.quantity > 0 && p.price_cents <= max_cents)
        .map(|p| p.name.clone())
        .collect()
}

fn main() {
    let products = vec![
        Product::new("pen", 120, 40),
        Product::new("notebook", 450, 0),
        Product::new("stapler", 899, 3),
        Product::new("eraser", 50, 12),
    ];

    println!("with tax: {:?}", prices_with_tax(&[100, 250, 999]));

    let names: Vec<&str> = in_stock(&products)
        .iter()
        .map(|p| p.name.as_str())
        .collect();
    println!("in stock: {names:?}");

    println!("parsed: {:?}", parse_numbers(&["4", " 8 ", "x", "15", ""]));
    println!("under 5.00: {:?}", cheap_names(&products, 500));

    let even_squares: Vec<u32> = (1..=10).filter(|n| n % 2 == 0).map(|n| n * n).collect();
    println!("even squares: {even_squares:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shop() -> Vec<Product> {
        vec![
            Product::new("pen", 120, 40),
            Product::new("notebook", 450, 0),
            Product::new("stapler", 899, 3),
            Product::new("eraser", 50, 12),
        ]
    }

    #[test]
    fn tax_is_added_and_rounded() {
        assert_eq!(prices_with_tax(&[100, 250, 999]), vec![118, 295, 1179]);
        assert!(prices_with_tax(&[]).is_empty());
    }

    #[test]
    fn in_stock_drops_empty_items() {
        let shop = shop();
        let names: Vec<&str> = in_stock(&shop).iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["pen", "stapler", "eraser"]);
    }

    #[test]
    fn parse_skips_bad_entries() {
        assert_eq!(parse_numbers(&["1", "two", " 3", "-4"]), vec![1, 3, -4]);
    }

    #[test]
    fn cheap_names_keeps_order() {
        assert_eq!(cheap_names(&shop(), 500), vec!["pen", "eraser"]);
        assert_eq!(cheap_names(&shop(), 10), Vec::<String>::new());
    }
}
