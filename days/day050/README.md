# Day 050: Mutex<T> & Locks

**Goal:** let several threads change shared data safely with `Mutex<T>`.

## Theory
- A `Mutex<T>` (mutual exclusion) guards a value so only one thread can use it at a time.
- `m.lock()` waits for the lock and returns a guard. Use the guard like `&mut T`. The lock is released when the guard is dropped, at the end of its scope.
- `lock()` returns a `Result`. It is `Err` only if another thread panicked while holding the lock (the mutex is **poisoned**). `.unwrap()` is the usual choice; `into_inner()` on the error recovers the data.
- To share a mutex between threads, put it in an `Arc`: `Arc<Mutex<T>>`.
- Hold the lock as briefly as you can. Do slow work (I/O, sleeping, heavy computation) before you lock or after you release.
- A **deadlock** happens when two threads each hold one lock and wait for the other. Always take several locks in the same order, or avoid holding two at once.
- `RwLock<T>` allows many readers or one writer. It helps when reads far outnumber writes.

## Code in `main.rs`
- `Bank` keeps balances in `Arc<Mutex<HashMap<..>>>`. Many threads deposit at once, and the final total is always right.
- `transfer` locks once and does both sides of the change inside that one lock, so no other thread sees money missing in between.
- `main` also shows a short lock scope with an explicit block.

## Exercise
Use an `RwLock` to write a `Settings` type with `get(key)` and `set(key, value)`, read it from four threads at once, and write it from one. Add a test.

## Run it
```bash
cd days/day050
rustc --edition 2021 --test main.rs -o /tmp/day050_test && /tmp/day050_test
rustc --edition 2021 main.rs -o /tmp/day050 && /tmp/day050
```
