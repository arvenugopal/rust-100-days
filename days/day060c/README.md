# Day 060c (bonus): Unsafe Code and Safe Wrappers

**Goal:** know what `unsafe` allows, why it exists, and how to hide a small unsafe core behind a safe function that nobody can misuse.

## Words to know
- **Undefined behaviour (UB):** a mistake, such as reading freed memory, after which the program may do anything: crash, give wrong answers, or seem fine until it doesn't. Safe Rust rules UB out.
- **Raw pointer:** `*const T` or `*mut T`. Like a reference, but the compiler doesn't check that it points at something valid.
- **Invariant:** a condition that must always be true, such as "this index is inside the slice".
- **Safe wrapper:** a normal function that checks the invariants, then does the unsafe work.
- **FFI (foreign function interface):** calling code written in another language, usually C.

## Theory
The borrow checker is careful: it rejects some programs that are actually correct because it can't prove them correct. `unsafe` is how you tell the compiler "I have checked this part myself". It does **not** switch off the borrow checker or type checks. It unlocks five extra abilities:

1. dereference a raw pointer,
2. call an `unsafe fn` (including C functions through FFI),
3. access or modify a `static mut`,
4. implement an `unsafe trait` (such as `Send` or `Sync`),
5. access fields of a `union`.

**Why it exists.** The standard library itself is built on small unsafe cores: `Vec` manages raw heap memory, `split_at_mut` hands out two non-overlapping `&mut` slices, and every call to the operating system goes through FFI. Python packages written in Rust (the Rust for AI track's PyO3 lesson) also cross an FFI boundary.

**The pattern: a safe wrapper.**
1. Keep the `unsafe` block as small as you can.
2. Check every invariant in safe code first (`assert!`, or return `None`/`Err`).
3. Write a `// SAFETY:` comment above each `unsafe` block explaining why it can't cause UB.
4. Expose only the safe function. If a caller can trigger UB through your safe API, your wrapper has a bug, not the caller.

```rust
pub fn first_half_mut(v: &mut [i32]) -> (&mut [i32], &mut [i32]) {
    let mid = v.len() / 2;
    let ptr = v.as_mut_ptr();
    // SAFETY: [0, mid) and [mid, len) don't overlap and both lie inside `v`.
    unsafe {
        (
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), v.len() - mid),
        )
    }
}
```

**Rules of thumb**
- Beginners rarely need `unsafe`. Look for a safe standard-library function first (`split_at_mut`, `swap`, `chunks_mut`).
- Test unsafe code hard, including edge cases such as empty slices. On nightly Rust, `cargo miri test` runs tests in an interpreter that detects many kinds of UB.
- An `unsafe fn` must document, in a `# Safety` section, what the caller has to guarantee.

## Code in `main.rs`
- `split_at_mut_safe(slice, mid)` rebuilds the standard `split_at_mut` with raw pointers behind a bounds check.
- `sum_fast(values)` reads with `get_unchecked` inside a loop whose bounds make every index valid.
- `c_abs(x)` calls the C library's `abs` through FFI and wraps it so `i32::MIN` (which C can't handle) never reaches it.
- `swap_ends(values)` is the exercise.

## Exercise
Write `swap_ends(values: &mut [i32])` that swaps the first and last elements using raw pointers and `std::ptr::swap`. It must do nothing for a slice of length 0 or 1, with no unsafe code running in that case. Then rewrite it with the safe `values.swap(0, len - 1)` and notice that the safe version is what you'd ship.

## Run it
```bash
cd days/day060c
rustc --edition 2021 --test main.rs -o /tmp/day060c_test && /tmp/day060c_test
rustc --edition 2021 main.rs -o /tmp/day060c && /tmp/day060c
```
