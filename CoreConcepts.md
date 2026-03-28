# Rust Core Concepts

The ideas that make Rust fundamentally different from other languages.

---

## 1. Ownership

Every value has exactly **one owner**. When the owner goes out of scope, the value is automatically freed — no garbage collector needed.

```rust
let s = String::from("hello");  // s owns the string
let t = s;                       // ownership MOVES to t
println!("{}", s);               // compile error — s no longer owns anything
```

**Three rules:**
1. Every value has one owner
2. There can only be one owner at a time
3. When the owner goes out of scope, the value is dropped

> In Python/JS a garbage collector tracks what's still in use and frees it later. Rust frees memory the moment the owner goes out of scope — no GC, no pauses, no guessing.

---

## 2. Borrowing & the Borrow Checker

Instead of transferring ownership, you can **borrow** a value with `&`. The borrow checker is a part of the compiler that enforces borrowing rules at compile time — this is the main reason Rust has so few runtime errors.

```rust
fn print_length(s: &String) {   // borrows s, does not own it
    println!("{}", s.len());
}   // borrow ends here, s is NOT dropped

let s = String::from("hello");
print_length(&s);               // lend s to the function
println!("{}", s);              // s still valid — we only lent it
```

**The rules the borrow checker enforces:**

| Rule | Why |
|---|---|
| Many `&T` (immutable borrows) at once is fine | reading in parallel is safe |
| Only one `&mut T` (mutable borrow) at a time | two writers = data corruption |
| Cannot have `&T` and `&mut T` at the same time | a reader + a writer = inconsistency |

```rust
let mut v = vec![1, 2, 3];

let a = &v;        // immutable borrow
let b = &v;        // fine — multiple readers allowed
println!("{} {}", a[0], b[0]);

let c = &mut v;    // mutable borrow — only one allowed
c.push(4);
// using `a` or `b` here would be a compile error
```

### How this kills runtime errors

Most crashes in other languages come from a small set of bugs:

| Bug | Python/JS | Rust |
|---|---|---|
| Use after free | possible | **compile error** — owner dropped, can't use |
| Null pointer dereference | possible (`None`, `undefined`) | **impossible** — `Option<T>` forces you to check |
| Data race (two threads writing at once) | possible | **compile error** — borrow rules prevent it |
| Buffer overflow | possible | **impossible** — bounds checked at compile + runtime |
| Dangling pointer | possible | **compile error** — borrow checker catches it |

The borrow checker doesn't find these bugs when your tests run or when your users hit them — it finds them **before the program compiles**. The program either compiles and is memory-safe, or it doesn't compile.

---

## 3. The Type System

Rust is **strongly and statically typed** — every variable's type is known at compile time and types cannot silently change.

```rust
let x: i32 = 5;
let y: f64 = 2.0;
let z = x + y;     // compile error — cannot add i32 and f64 directly
```

The compiler catches type mismatches, wrong function arguments, and missing return values before the program ever runs.

> In Python/JS types are checked at runtime — a type error only appears when that line of code actually executes. In Rust it's a compile error.

---

## 4. No Null — `Option<T>`

Rust has no `null`, `nil`, or `undefined`. A value that might not exist is wrapped in `Option<T>`. The compiler forces you to handle the "nothing" case before you can use the value.

```rust
let name: Option<String> = Some("Alice".to_string());
// or
let name: Option<String> = None;

// You MUST check before using it
match name {
    Some(n) => println!("Hello, {}", n),
    None    => println!("No name provided"),
}
```

> Tony Hoare, who invented null, called it his "billion dollar mistake" — null references have caused countless crashes. Rust eliminates the problem entirely at the type level.

---

## 5. No Exceptions — `Result<T, E>`

Rust has no exceptions. Functions that can fail return `Result<T, E>`. The caller is forced by the compiler to handle both success and failure — errors cannot be silently ignored.

```rust
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 { Err("division by zero".to_string()) }
    else        { Ok(a / b) }
}
```

> In Python/JS an exception can be thrown from anywhere and travel invisibly up the call stack. In Rust, if a function can fail, its return type says so — it's part of the contract, not a surprise.

---

## 6. Zero-Cost Abstractions

High-level features — iterators, generics, closures, traits — compile down to the same machine code as hand-written low-level code. You pay nothing at runtime for using them.

```rust
// High-level iterator chain
let sum: i32 = (1..=100).filter(|x| x % 2 == 0).sum();

// Compiles to the same assembly as a hand-written for loop
```

> In Python, a list comprehension is elegant but slower than a manual loop. In Rust, the abstraction and the manual loop produce identical machine code.

---

## 7. Memory Management Without a Garbage Collector

Rust frees memory **deterministically** — the moment an owner goes out of scope. No garbage collector runs in the background, no pause-the-world collection, no unpredictable memory spikes.

```
Python/JS:  allocate → use → GC decides when to free  (unpredictable)
Rust:       allocate → use → scope ends → freed immediately (deterministic)
```

This is why Rust is used in systems programming, game engines, and embedded devices — places where you cannot afford GC pauses or need precise control over memory.

---

## 8. Concurrency Without Data Races

The same ownership and borrowing rules that prevent memory bugs also prevent data races. Two threads cannot write to the same data at the same time — the compiler makes it impossible.

```rust
use std::thread;

let v = vec![1, 2, 3];
let handle = thread::spawn(move || {
    // `move` transfers ownership of `v` into the thread
    println!("{:?}", v);
});

// using `v` here would be a compile error — it was moved
handle.join().unwrap();
```

> In Python/JS data races are caught by testing or in production. In Rust they are a compile error — you cannot ship a data race.

---

## Summary

| Feature | What it prevents |
|---|---|
| Ownership | memory leaks, use-after-free |
| Borrow checker | data races, dangling pointers |
| No null | null pointer crashes |
| No exceptions | silently ignored errors |
| Static types | type mismatch bugs at runtime |
| Bounds checking | buffer overflows |

Rust's core idea: **find every class of bug at compile time so it cannot exist at runtime.** The compiler is strict and the learning curve is steep — but once it compiles, a large category of bugs is simply impossible.
