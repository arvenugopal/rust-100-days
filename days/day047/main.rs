// Day 047: Rc<T> reference counting
// Rc lets several owners share one value on a single thread. Cloning an Rc
// only bumps a counter; the value is freed when the last owner goes away.
use std::rc::{Rc, Weak};

#[derive(Debug)]
pub struct Author {
    pub name: String,
    pub country: String,
}

#[derive(Debug)]
pub struct Book {
    pub title: String,
    pub author: Rc<Author>, // many books can point at the same author
}

impl Book {
    pub fn new(title: &str, author: &Rc<Author>) -> Self {
        Book {
            title: title.to_string(),
            author: Rc::clone(author),
        }
    }
}

/// Exercise: titles of books by the named author.
pub fn books_by(books: &[Book], name: &str) -> Vec<String> {
    books
        .iter()
        .filter(|b| b.author.name == name)
        .map(|b| b.title.clone())
        .collect()
}

fn main() {
    let tolkien = Rc::new(Author {
        name: "J. R. R. Tolkien".into(),
        country: "UK".into(),
    });
    println!("count after creating: {}", Rc::strong_count(&tolkien));

    let books = vec![
        Book::new("The Hobbit", &tolkien),
        Book::new("The Silmarillion", &tolkien),
    ];
    println!("count with two books: {}", Rc::strong_count(&tolkien));
    println!(
        "same author in memory? {}",
        Rc::ptr_eq(&books[0].author, &books[1].author)
    );

    let watcher: Weak<Author> = Rc::downgrade(&tolkien);
    println!("weak count: {}", Rc::weak_count(&tolkien));
    println!("titles: {:?}", books_by(&books, "J. R. R. Tolkien"));

    drop(books);
    println!("count after dropping books: {}", Rc::strong_count(&tolkien));
    println!("from {}", tolkien.country);

    drop(tolkien);
    println!(
        "weak upgrade after last owner left: {:?}",
        watcher.upgrade()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn author(name: &str) -> Rc<Author> {
        Rc::new(Author {
            name: name.into(),
            country: "IN".into(),
        })
    }

    #[test]
    fn clones_share_one_value() {
        let a = author("R. K. Narayan");
        let b = Book::new("Malgudi Days", &a);
        assert_eq!(Rc::strong_count(&a), 2);
        assert!(Rc::ptr_eq(&a, &b.author));
    }

    #[test]
    fn count_drops_when_books_go() {
        let a = author("R. K. Narayan");
        {
            let _books = [
                Book::new("Swami and Friends", &a),
                Book::new("The Guide", &a),
            ];
            assert_eq!(Rc::strong_count(&a), 3);
        }
        assert_eq!(Rc::strong_count(&a), 1);
    }

    #[test]
    fn books_by_filters_on_author() {
        let a = author("A");
        let b = author("B");
        let books = vec![
            Book::new("one", &a),
            Book::new("two", &b),
            Book::new("three", &a),
        ];
        assert_eq!(books_by(&books, "A"), vec!["one", "three"]);
    }

    #[test]
    fn weak_does_not_keep_value_alive() {
        let a = author("gone");
        let w = Rc::downgrade(&a);
        assert!(w.upgrade().is_some());
        drop(a);
        assert!(w.upgrade().is_none());
    }
}
