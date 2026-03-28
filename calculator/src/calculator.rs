// calculator.rs — the Calculator struct and all its logic.
//
// This module owns the history Vec and exposes methods to
// parse, evaluate, and query past calculations.

use crate::error::CalcError;
use crate::history::HistoryEntry;
use crate::operation::Operation;

pub struct Calculator {
    // Rust concept — Vec<T>: a heap-allocated growable array.
    // `T` is the element type (HistoryEntry here).
    // The field is private — callers use the public methods below.
    history: Vec<HistoryEntry>,
}

impl Calculator {
    pub fn new() -> Self {
        Calculator {
            history: Vec::new(),
        }
    }

    // Parses a single char into an Operation.
    // Returns Result<T, E> — Ok on success, Err on failure.
    // `Self::` calls an associated function on the same type.
    fn parse_operator(ch: char) -> Result<Operation, CalcError> {
        match ch {
            '+' => Ok(Operation::Add),
            '-' => Ok(Operation::Subtract),
            '*' => Ok(Operation::Multiply),
            '/' => Ok(Operation::Divide),
            '%' => Ok(Operation::Modulo),
            '^' => Ok(Operation::Power),
            // `_` is the wildcard/catch-all pattern
            _   => Err(CalcError::UnknownOperator(ch)),
        }
    }

    // Performs arithmetic given two operands and an operator.
    // `&self`       — immutable borrow; we only read, never mutate.
    // `op: &Operation` — borrow the operation rather than move/copy it.
    fn calculate(&self, left: f64, op: &Operation, right: f64) -> Result<f64, CalcError> {
        match op {
            Operation::Add      => Ok(left + right),
            Operation::Subtract => Ok(left - right),
            Operation::Multiply => Ok(left * right),
            Operation::Divide   => {
                if right == 0.0 {
                    Err(CalcError::DivisionByZero)
                } else {
                    Ok(left / right)
                }
            }
            Operation::Modulo   => {
                if right == 0.0 {
                    Err(CalcError::DivisionByZero)
                } else {
                    Ok(left % right)
                }
            }
            // `f64::powf` is a method on the primitive f64 type.
            Operation::Power    => Ok(left.powf(right)),
        }
    }

    // Parses and evaluates an expression string like "3.5 + 2".
    // `&mut self` — mutable borrow so we can push to self.history.
    // `input: &str` — a string *slice* (borrowed view, no ownership transfer).
    pub fn evaluate(&mut self, input: &str) -> Result<f64, CalcError> {
        let input = input.trim();

        // `.splitn(3, ' ')` splits on spaces into at most 3 chunks.
        // `.collect::<Vec<&str>>()` drives the lazy iterator into a Vec.
        // Turbofish `::<Vec<&str>>` specifies the concrete type to collect into.
        let parts: Vec<&str> = input.splitn(3, ' ').collect();

        if parts.len() != 3 {
            return Err(CalcError::InvalidInput(
                "expected format: <number> <op> <number>  e.g. 3 + 5".to_string(),
            ));
        }

        // `.parse::<f64>()` → Result<f64, ParseFloatError>
        // `.map_err(|e| ...)` converts the error using a closure.
        // Rust concept — CLOSURES: `|e| ...` is an anonymous function that
        // captures its environment. The `|args|` syntax is Rust's lambda.
        let left: f64 = parts[0]
            .parse::<f64>()
            .map_err(|e| CalcError::InvalidInput(format!("left operand: {}", e)))?;
        // Rust concept — `?` OPERATOR: if the Result is Err, return that
        // error from the *current* function immediately. If Ok, unwrap the value.

        // `.chars().next()` returns Option<char> — Some(ch) or None.
        // `.ok_or_else(|| ...)` converts Option → Result.
        let op_char = parts[1]
            .chars()
            .next()
            .ok_or_else(|| CalcError::InvalidInput("operator is empty".to_string()))?;

        let op = Self::parse_operator(op_char)?;

        let right: f64 = parts[2]
            .parse::<f64>()
            .map_err(|e| CalcError::InvalidInput(format!("right operand: {}", e)))?;

        let result = self.calculate(left, &op, right)?;

        // `.clone()` makes a deep copy of `op` because we already passed
        // a reference to `calculate` and Rust won't let us partially move it.
        self.history.push(HistoryEntry::new(left, op.clone(), right, result));

        Ok(result)
    }

    // `&self` — read-only borrow; we only print, never mutate.
    pub fn print_history(&self) {
        if self.history.is_empty() {
            println!("No history yet.");
            return;
        }
        println!("\n--- Calculation History ---");
        // `.iter()` yields references (&HistoryEntry) without consuming the Vec.
        // `.enumerate()` wraps each item as (index, item).
        for (i, entry) in self.history.iter().enumerate() {
            println!("  {}. {}", i + 1, entry);
        }
        println!("---------------------------\n");
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
        println!("History cleared.");
    }

    // Returns the last result as Option<f64>.
    // Rust concept — OPTION<T>: represents either Some(value) or None.
    // It is Rust's null-safe alternative to nullable pointers.
    pub fn last_result(&self) -> Option<f64> {
        // `.last()` → Option<&HistoryEntry>
        // `.map(|e| e.result)` transforms the inner value if Some, leaves None as-is.
        self.history.last().map(|e| e.result)
    }
}

// ============================================================
// TESTS — compiled only when running `cargo test`
// ============================================================
#[cfg(test)]
mod tests {
    // `super::*` imports everything from the parent module (calculator.rs).
    use super::*;

    #[test]
    fn test_addition() {
        let mut calc = Calculator::new();
        assert_eq!(calc.evaluate("3 + 4").unwrap(), 7.0);
    }

    #[test]
    fn test_subtraction() {
        let mut calc = Calculator::new();
        assert_eq!(calc.evaluate("10 - 3").unwrap(), 7.0);
    }

    #[test]
    fn test_multiplication() {
        let mut calc = Calculator::new();
        assert_eq!(calc.evaluate("6 * 7").unwrap(), 42.0);
    }

    #[test]
    fn test_division() {
        let mut calc = Calculator::new();
        assert_eq!(calc.evaluate("15 / 4").unwrap(), 3.75);
    }

    #[test]
    fn test_modulo() {
        let mut calc = Calculator::new();
        assert_eq!(calc.evaluate("10 % 3").unwrap(), 1.0);
    }

    #[test]
    fn test_power() {
        let mut calc = Calculator::new();
        assert_eq!(calc.evaluate("2 ^ 10").unwrap(), 1024.0);
    }

    #[test]
    fn test_division_by_zero() {
        let mut calc = Calculator::new();
        assert!(matches!(
            calc.evaluate("5 / 0"),
            Err(CalcError::DivisionByZero)
        ));
    }

    #[test]
    fn test_invalid_input() {
        let mut calc = Calculator::new();
        assert!(matches!(
            calc.evaluate("abc + 1"),
            Err(CalcError::InvalidInput(_))
        ));
    }

    #[test]
    fn test_unknown_operator() {
        let mut calc = Calculator::new();
        assert!(matches!(
            calc.evaluate("3 @ 4"),
            Err(CalcError::UnknownOperator('@'))
        ));
    }

    #[test]
    fn test_history_length() {
        let mut calc = Calculator::new();
        calc.evaluate("1 + 1").unwrap();
        calc.evaluate("2 * 3").unwrap();
        assert_eq!(calc.history.len(), 2);
    }

    #[test]
    fn test_last_result() {
        let mut calc = Calculator::new();
        assert_eq!(calc.last_result(), None);
        calc.evaluate("7 + 3").unwrap();
        assert_eq!(calc.last_result(), Some(10.0));
    }

    #[test]
    fn test_float_arithmetic() {
        let mut calc = Calculator::new();
        let result = calc.evaluate("1.5 + 2.3").unwrap();
        assert!((result - 3.8).abs() < 1e-10);
    }
}
