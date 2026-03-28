// main.rs — program entry point and REPL (Read-Eval-Print Loop).
//
// Rust concept — MODULES: `mod <name>` tells the compiler to look for
// `src/<name>.rs` and compile it as a submodule of this crate.
// Items are private by default; only `pub` things are visible here.

mod calculator;
mod error;
mod history;
mod operation;

// `use` brings specific items into scope so we don't need the full path.
use calculator::Calculator;
use std::io::{self, Write};

fn print_help() {
    println!("\n┌─────────────────────────────────────────┐");
    println!("│           Rust Calculator                │");
    println!("├─────────────────────────────────────────┤");
    println!("│  Usage: <number> <op> <number>           │");
    println!("│  Operators: + - * / % ^                  │");
    println!("│  Example:   3.5 * 2                      │");
    println!("│                                          │");
    println!("│  Commands:                               │");
    println!("│    history   — show past calculations    │");
    println!("│    clear     — clear history             │");
    println!("│    last      — show last result          │");
    println!("│    help      — show this message         │");
    println!("│    quit / q  — exit                      │");
    println!("└─────────────────────────────────────────┘\n");
}

// Reads one line from stdin and returns it trimmed.
// Returns Result<String, io::Error> so the caller can handle I/O failures.
fn read_line(prompt: &str) -> Result<String, io::Error> {
    print!("{}", prompt);
    // `.flush()` ensures the prompt appears before we block on input.
    io::stdout().flush()?;

    let mut input = String::new();
    // `&mut input` is a mutable reference — read_line needs to write into it.
    io::stdin().read_line(&mut input)?;

    // `.trim()` returns &str (a borrowed slice); `.to_string()` makes it owned
    // so we can return it without lifetime issues.
    Ok(input.trim().to_string())
}

fn main() {
    // Rust concept — MUTABILITY: variables are immutable by default.
    // `mut` opts into mutability — required here because we call &mut self methods.
    let mut calc = Calculator::new();

    print_help();

    // `loop` runs forever; exit with `break` or `return`.
    loop {
        let input = match read_line(">> ") {
            Ok(line) => line,
            Err(e) => {
                eprintln!("Failed to read input: {}", e);
                break;
            }
        };

        if input.is_empty() {
            continue; // skip blank lines, go to next iteration
        }

        // Match on the string slice view of `input`.
        // `|` between patterns means "or" — either arm matches.
        match input.as_str() {
            "quit" | "q" | "exit" => {
                println!("Goodbye!");
                break;
            }
            "history" => calc.print_history(),
            "clear"   => calc.clear_history(),
            "help"    => print_help(),
            "last"    => {
                // last_result() returns Option<f64> — must handle Some and None.
                match calc.last_result() {
                    Some(val) => println!("Last result: {}", val),
                    None      => println!("No calculations yet."),
                }
            }
            // `_` catches everything else — treat it as an expression.
            _ => match calc.evaluate(&input) {
                Ok(result) => println!("= {}", result),
                Err(e)     => eprintln!("{}", e),
            },
        }
    }
}
