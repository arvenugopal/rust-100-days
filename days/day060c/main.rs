// Day 060c (bonus): Unsafe Code and Safe Wrappers
// `unsafe` unlocks raw pointers, unsafe functions and FFI. The rule: check every
// invariant in safe code, keep the unsafe block tiny, and explain it with SAFETY.

use std::ffi::c_int;

/// Split a mutable slice into two non-overlapping mutable halves at `mid`.
/// Returns None if `mid` is past the end, so the unsafe part can't misbehave.
pub fn split_at_mut_safe(values: &mut [i32], mid: usize) -> Option<(&mut [i32], &mut [i32])> {
    let len = values.len();
    if mid > len {
        return None;
    }
    let ptr = values.as_mut_ptr();
    // SAFETY: mid <= len, so [0, mid) and [mid, len) are both inside `values`,
    // they don't overlap, and both borrow from `values` for the same lifetime.
    unsafe {
        Some((
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        ))
    }
}

/// Sum without bounds checks inside the loop.
pub fn sum_fast(values: &[i64]) -> i64 {
    let mut total = 0;
    for i in 0..values.len() {
        // SAFETY: the loop runs i from 0 to len - 1, so every index is in bounds.
        total += unsafe { *values.get_unchecked(i) };
    }
    total
}

extern "C" {
    // The C standard library's abs(). Rust links it on every platform it supports.
    fn abs(x: c_int) -> c_int;
}

/// Absolute value via C. C's abs(INT_MIN) is undefined, so refuse that input.
pub fn c_abs(x: i32) -> Option<i32> {
    if x == i32::MIN {
        return None;
    }
    // SAFETY: abs has no preconditions other than not receiving INT_MIN,
    // which is ruled out above; c_int is i32 on all supported targets.
    Some(unsafe { abs(x) })
}

/// Exercise: swap the first and last elements through raw pointers.
pub fn swap_ends(values: &mut [i32]) {
    let len = values.len();
    if len < 2 {
        return;
    }
    let ptr = values.as_mut_ptr();
    // SAFETY: len >= 2, so index 0 and len - 1 are distinct, valid elements.
    unsafe {
        std::ptr::swap(ptr, ptr.add(len - 1));
    }
}

/// The safe version you would actually ship.
pub fn swap_ends_safe(values: &mut [i32]) {
    if values.len() >= 2 {
        let last = values.len() - 1;
        values.swap(0, last);
    }
}

fn main() {
    let mut numbers = [1, 2, 3, 4, 5, 6];
    if let Some((left, right)) = split_at_mut_safe(&mut numbers, 2) {
        left[0] = 100; // both halves can be changed at once
        right[0] = 300;
    }
    println!("after split_at_mut_safe: {numbers:?}");
    println!(
        "split past the end: {:?}",
        split_at_mut_safe(&mut numbers, 99).is_none()
    );

    println!("sum_fast = {}", sum_fast(&[10, 20, 30]));
    println!(
        "c_abs(-42) = {:?}, c_abs(i32::MIN) = {:?}",
        c_abs(-42),
        c_abs(i32::MIN)
    );

    let mut ends = [1, 2, 3];
    swap_ends(&mut ends);
    println!("swap_ends: {ends:?}");

    let x = 5;
    let raw = &x as *const i32; // making a raw pointer is safe...
                                // SAFETY: `raw` points at `x`, which is alive for this whole block.
    let read = unsafe { *raw }; // ...only dereferencing it needs unsafe
    println!("read through a raw pointer: {read}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_matches_the_standard_library() {
        for mid in 0..=4 {
            let mut a = [1, 2, 3, 4];
            let mut b = a;
            let (l1, r1) = split_at_mut_safe(&mut a, mid).unwrap();
            let (l2, r2) = b.split_at_mut(mid);
            assert_eq!((&*l1, &*r1), (&*l2, &*r2));
        }
        assert!(split_at_mut_safe(&mut [1, 2], 3).is_none());
        assert!(split_at_mut_safe(&mut [], 0).is_some());
    }

    #[test]
    fn sums_including_empty() {
        assert_eq!(sum_fast(&[]), 0);
        assert_eq!(sum_fast(&[1, -2, 3]), 2);
    }

    #[test]
    fn c_abs_guards_the_edge() {
        assert_eq!(c_abs(-7), Some(7));
        assert_eq!(c_abs(0), Some(0));
        assert_eq!(c_abs(i32::MIN), None);
    }

    #[test]
    fn swap_ends_both_versions_agree() {
        for len in 0..5 {
            let mut a: Vec<i32> = (0..len).collect();
            let mut b = a.clone();
            swap_ends(&mut a);
            swap_ends_safe(&mut b);
            assert_eq!(a, b);
        }
        let mut v = [1, 2, 3];
        swap_ends(&mut v);
        assert_eq!(v, [3, 2, 1]);
    }
}
