# Rust Concepts — Quick Reference

A brief reference for the Rust-specific concepts used in this project.

---

## Attributes `#[...]`

Metadata attached to a piece of code, processed at **compile time**. They give instructions to the compiler — generating code, enabling features, or conditionally including blocks.

```rust
#[derive(Debug, Clone)]   // auto-generate Debug and Clone implementations
#[cfg(test)]              // only compile this block when running `cargo test`
#[test]                   // mark this function as a test case
```

> Like Python's `@dataclass` or `@staticmethod`, but they run at compile time, not runtime. No runtime overhead.

---

## Traits

A trait is a contract — it defines a set of methods a type must implement. Like interfaces in other languages.

```rust
impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "+")
    }
}
```

Once a type implements `Display`, `{}` formatting works on it everywhere — `println!`, `format!`, `write!`, etc.

> Like Python's dunder methods (`__str__`, `__eq__`). Implement the method once, the language uses it automatically.

---

## Enums

Rust enums are richer than in most languages — each variant can carry its own data. Known as **algebraic types**.

```rust
enum CalcError {
    DivisionByZero,
    InvalidInput(String),   // carries a String
    UnknownOperator(char),  // carries a char
}
```

> Like a Python `Enum`, but variants can hold data. No need for a separate struct to attach context to an error.

---

## Pattern Matching `match`

Exhaustive branching on a value. The compiler forces you to handle every possible case — no accidental gaps.

```rust
match operation {
    Operation::Add      => Ok(left + right),
    Operation::Divide   => {
        if right == 0.0 { Err(CalcError::DivisionByZero) } else { Ok(left / right) }
    }
    _                   => Err(...)   // `_` is the catch-all
}
```

> Like a `switch` statement in JS, but exhaustive — the compiler errors if you miss a case.

---

## Ownership & Borrowing

Every value has exactly one owner. When the owner goes out of scope, the value is dropped (freed). To share access without transferring ownership, you **borrow** with `&`.

```rust
fn calculate(&self, op: &Operation) { ... }
//           ^----  ^-------------- immutable borrows — read-only, no copy
```

- `&T` — immutable borrow, read-only access
- `&mut T` — mutable borrow, one at a time
- No `&` — ownership moves or the type is copied

> There is no equivalent in Python/JS — memory is managed by a garbage collector there. Rust's ownership model gives memory safety without a GC.

---

## `Result<T, E>` — Error Handling

Errors in Rust are **values returned** from a function, not exceptions thrown at runtime. Every function that can fail says so in its return type — the compiler forces the caller to handle both outcomes.

```rust
fn evaluate(&mut self, input: &str) -> Result<f64, CalcError>
//                                     ^^^^^^^^^^^^^^^^^^^^
//                        can succeed with f64, or fail with CalcError
```

Handle it with `match`:
```rust
match calc.evaluate("3 + 4") {
    Ok(result) => println!("{}", result),
    Err(e)     => println!("{}", e),
}
```

> In Python/JS, errors are surprises thrown at you. In Rust, errors are values handed back to you — and you cannot ignore them.

---

## The `?` Operator

Shorthand for "if this is an `Err`, return it immediately from the current function; otherwise unwrap the `Ok` value."

```rust
let left: f64 = parts[0].parse::<f64>()
    .map_err(|e| CalcError::InvalidInput(e.to_string()))?;
//                                                      ^
//              if parse fails, return the Err right here
```

> Like re-throwing an exception in a `catch` block, but in one character.

---

## `Option<T>` — Nullable Values

Represents a value that may or may not exist. Either `Some(value)` or `None`. Rust's replacement for `null` / `undefined` — you cannot forget to check it, the compiler enforces it.

```rust
fn last_result(&self) -> Option<f64> {
    self.history.last().map(|e| e.result)
}

match calc.last_result() {
    Some(val) => println!("Last: {}", val),
    None      => println!("No results yet"),
}
```

> Like Python's `Optional[float]` type hint — but enforced at compile time, not just documentation.

---

## Structs & `impl`

A struct groups related data. Methods live in a separate `impl` block.

```rust
struct Calculator {
    history: Vec<HistoryEntry>,
}

impl Calculator {
    fn new() -> Self { ... }          // constructor (Self = Calculator)
    fn evaluate(&mut self, ...) { }   // method
}
```

> Like a class, but data and methods are defined separately. `Self` is shorthand for the type being implemented.

---

## Closures

Anonymous functions that can capture variables from their surrounding scope.

```rust
.map_err(|e| CalcError::InvalidInput(e.to_string()))
//       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
//       a closure — takes `e`, returns a CalcError
```

> Like arrow functions in JS `(e) => ...` or lambdas in Python `lambda e: ...`.

---

## Modules

Each file is a module. Items are private by default — `pub` makes them visible to other modules. The `mod` keyword tells the compiler to look for and compile a file.

```rust
// main.rs
mod calculator;    // compile src/calculator.rs
mod error;         // compile src/error.rs

use calculator::Calculator;   // bring Calculator into scope
```

> Like `import` in Python or JS, but you also have to declare the module exists with `mod` before you can `use` it.

---

## Vectors `Vec<T>`

A heap-allocated, growable array. `T` is the element type.

```rust
let mut history: Vec<HistoryEntry> = Vec::new();
history.push(entry);          // add to the end
history.last()                // get last element → Option<&HistoryEntry>
history.iter().enumerate()    // iterate with index
```

> Like a Python `list` or JS `Array`, but the element type is fixed at compile time.

---

## Immutability by Default

All variables are immutable unless you explicitly opt in with `mut`. This prevents accidental modification and is a core Rust safety feature.

```rust
let x = 5;         // immutable — cannot reassign
let mut y = 5;     // mutable — can reassign
y += 1;            // ok
x += 1;            // compile error
```

> The opposite of most languages — Python and JS let you reassign anything by default.
