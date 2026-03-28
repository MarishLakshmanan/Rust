// operation.rs — defines the Operation enum and how to display it.
//
// Rust concept — MODULES: each file is automatically a module whose name
// matches the filename. You expose items to other modules with `pub`.
// Without `pub`, everything is private to this module by default.

use std::fmt;

// `pub` makes the enum visible to other modules that import this one.
// `#[derive(Debug, Clone)]` auto-generates the Debug (for {:?} printing)
// and Clone (for .clone()) trait implementations.
#[derive(Debug, Clone)]
pub enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Power,
}

// Implement the standard `Display` trait so `{}` formatting works.
// Traits are Rust's version of interfaces — implementing Display says
// "this type knows how to format itself as a human-readable string".
impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `match` on `self` (a reference to the current variant).
        // Every arm must return the same type — here fmt::Result.
        let symbol = match self {
            Operation::Add      => "+",
            Operation::Subtract => "-",
            Operation::Multiply => "*",
            Operation::Divide   => "/",
            Operation::Modulo   => "%",
            Operation::Power    => "^",
        };
        write!(f, "{}", symbol)
    }
}
