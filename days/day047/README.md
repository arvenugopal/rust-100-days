# Day 047: Rc<T> Reference Counting

**Goal:** share one value between several owners with `Rc<T>`.

## Theory
- Normally a value has exactly one owner. `Rc<T>` (reference counted) lets several parts of a program own the same value.
- `Rc::clone(&a)` doesn't copy the data. It adds one to a counter and gives you another pointer to the same value. Write `Rc::clone(&a)` instead of `a.clone()` so readers can see it's cheap.
- When the last `Rc` is dropped, the count reaches zero and the value is freed. `Rc::strong_count(&a)` shows the current count.
- `Rc` gives shared **read-only** access. To change the value you also need `RefCell` (Day 48).
- `Rc` is for one thread only. It isn't `Send`, so the compiler won't let you move it to another thread. Use `Arc` for that (Day 49).
- Two `Rc`s pointing at each other never reach zero and leak. `Weak` (from `Rc::downgrade`) is a pointer that doesn't count, used for back-links such as child to parent.

## Code in `main.rs`
- `Author` is shared by several `Book`s through `Rc<Author>`, so the author's details are stored once.
- `main` prints the strong count as books are created and dropped.
- `Weak` shows a pointer that doesn't keep the author alive.

## Exercise
Write `books_by(books, name)` that returns the titles of the books whose author has that name. Then check in a test that the author's strong count drops back to 1 after the books are dropped.

## Run it
```bash
cd days/day047
rustc --edition 2021 --test main.rs -o /tmp/day047_test && /tmp/day047_test
rustc --edition 2021 main.rs -o /tmp/day047 && /tmp/day047
```
