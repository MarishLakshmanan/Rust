// history.rs — a single recorded calculation.
//
// Rust concept — STRUCTS: group related data fields together.
// Methods live in a separate `impl` block, keeping data and
// behaviour cleanly separated.

use std::fmt;

// Import Operation from the sibling module `operation`.
// `super` refers to the parent module (the crate root, main.rs / lib.rs).
// `crate::` always refers to the crate root regardless of nesting depth.
use crate::operation::Operation;

#[derive(Debug, Clone)]
pub struct HistoryEntry {
    pub left:   f64,         // f64 = 64-bit float
    pub op:     Operation,
    pub right:  f64,
    pub result: f64,
}

impl HistoryEntry {
    // Associated function (no `self`) — conventional constructor.
    // Returns `Self`, which is an alias for the type being implemented.
    // The last expression without a semicolon is the implicit return value.
    pub fn new(left: f64, op: Operation, right: f64, result: f64) -> Self {
        HistoryEntry { left, op, right, result }
        // Rust concept — FIELD INIT SHORTHAND: when the variable name
        // matches the field name you can write `left` instead of `left: left`.
    }
}

impl fmt::Display for HistoryEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {} = {}", self.left, self.op, self.right, self.result)
    }
}
