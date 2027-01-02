# Day 008b (bonus): Memory: the Stack and the Heap

**Goal:** picture where your values live in memory, so ownership (Day 9), moves (Day 10) and `Box` (Day 46) make sense instead of feeling like rules to memorise.

## Words to know
- **Memory:** the computer's working space while a program runs. Every value sits at an **address** in it.
- **Stack:** a fast, tidy area where each function call gets a block ("frame") for its local variables. The block is thrown away when the function returns.
- **Heap:** a big, flexible area for data whose size isn't known in advance or that must outlive one function call.
- **Pointer:** a value that holds an address, i.e. says "the real data is over there".
- **Allocate / free:** ask for heap space / give it back.

## Theory
**The stack** works like a pile of plates. Calling a function puts a plate on top holding its local variables; returning removes that plate. This is very fast (just move one marker), but every value on the stack must have a size known at compile time: `i32` is always 4 bytes, `[u8; 16]` is always 16 bytes.

**The heap** is for data that can grow or whose size is only known at run time: the text a user types, a list that gets longer. The program asks the allocator for space, gets back an address, and must give the space back later. That's slower than the stack, and in languages like C forgetting to free (a leak) or freeing twice (a crash) are classic bugs.

**How Rust types use both.** A `String` is three stack values, a pointer, a length and a capacity (24 bytes on a 64-bit machine), plus the characters themselves on the heap. `Vec<T>` is the same shape. `Box<T>` is just a pointer to one value on the heap.

```text
 stack (main's frame)                heap
 ┌──────────────────────┐          ┌───┬───┬───┬───┬───┐
 │ name: ptr ───────────┼────────► │ A │ s │ h │ a │   │
 │       len = 4        │          └───┴───┴───┴───┴───┘
 │       cap = 5        │
 │ age:  30  (i32)      │   <- lives entirely on the stack
 └──────────────────────┘
```

**Why ownership exists.** Someone has to free that heap space exactly once. In Rust, the **owner** frees it when it goes out of scope (this is called *drop*). When you write `let b = a;` with a `String`, only the 24 stack bytes are copied, and ownership **moves** to `b`; `a` can't be used any more, so the heap text is freed once, by `b`. Types that live only on the stack, such as `i32`, are `Copy`: both variables get their own value and nothing is freed twice.

**Capacity vs length.** A `Vec` or `String` usually asks for more heap space than it needs (capacity), so pushing doesn't allocate every time. When it's full, it allocates a bigger block (about double), copies everything over, and frees the old block. `Vec::with_capacity(n)` avoids those copies when you know the size ahead.

**`std::mem::size_of`** tells you how many stack bytes a type takes. The heap part isn't included.

## Code in `main.rs`
- `stack_sizes()` returns the stack size of several types, showing that every `String` is the same size however long its text is.
- `growth_steps(n)` pushes `n` items and records each time the capacity changed, i.e. each new heap allocation.
- `Noisy` implements `Drop` and logs when it's freed, so you can watch the owner clean up in reverse order at the end of a scope.

## Exercise
Write `growth_steps(n: usize) -> Vec<usize>` that pushes `0..n` into an empty `Vec<usize>` and records the new capacity every time it changes. Then write a second version using `Vec::with_capacity(n)` and check that it records no changes at all.

## Run it
```bash
cd days/day008b
rustc --edition 2021 --test main.rs -o /tmp/day008b_test && /tmp/day008b_test
rustc --edition 2021 main.rs -o /tmp/day008b && /tmp/day008b
```
