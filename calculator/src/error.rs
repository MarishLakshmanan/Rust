// error.rs — custom error type for the calculator.
//
// Rust concept — ERROR HANDLING: Rust has no exceptions. Instead,
// fallible functions return Result<T, E>. Defining your own error
// enum (rather than using a generic string) lets callers match on
// the specific failure case and handle each one differently.

use std::fmt;

#[derive(Debug)]
pub enum CalcError {
    DivisionByZero,
    // This variant *carries* a String describing what went wrong.
    // Enum variants can hold data — this is called an "algebraic type".
    InvalidInput(String),
    UnknownOperator(char),
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcError::DivisionByZero      => write!(f, "Error: division by zero"),
            // `msg` binds to the String stored inside the variant.
            CalcError::InvalidInput(msg)   => write!(f, "Error: invalid input — {}", msg),
            CalcError::UnknownOperator(ch) => write!(f, "Error: unknown operator '{}'", ch),
        }
    }
}
