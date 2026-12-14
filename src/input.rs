//! Functions for reading what the user types on the keyboard.

use std::io::{self, Write};

use crate::storage::SEPARATOR;

/// Shows a prompt and reads one line from the keyboard.
/// Returns the trimmed text, or `None` when there is no more input.
pub fn read_input(prompt: &str) -> Option<String> {
    print!("{}", prompt);
    io::stdout().flush().expect("Failed to flush output");

    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(0) => None, // end of input
        Ok(_) => Some(input.trim().to_string()),
        Err(error) => {
            println!("Error reading input: {}", error);
            None
        }
    }
}

/// Keeps asking until the user types a valid value (not empty and
/// without the '|' separator). Returns `None` if the input ends first.
pub fn read_required(prompt: &str) -> Option<String> {
    loop {
        let value = read_input(prompt)?;

        if value.is_empty() {
            println!("This field cannot be empty. Please try again.");
        } else if value.contains(SEPARATOR) {
            // '|' separates fields in the data file, so it cannot be used.
            println!(
                "The '{}' character is not allowed. Please try again.",
                SEPARATOR
            );
        } else {
            return Some(value);
        }
    }
}