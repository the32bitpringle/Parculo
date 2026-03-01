use serde::{de::DeserializeOwned, Serialize};
use std::io::{self, Read, Write};

/// The main entry point for a Parculo task.
/// It reads the input from stdin, calls the provided function, and writes the output to stdout.
pub fn run_task<I, O, F>(f: F)
where
    I: DeserializeOwned,
    O: Serialize,
    F: FnOnce(I) -> O,
{
    let mut input_str = String::new();
    if let Err(e) = io::stdin().read_to_string(&mut input_str) {
        eprintln!("Failed to read from stdin: {}", e);
        return;
    }

    let input: I = match serde_json::from_str(&input_str) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("Failed to parse input JSON: {}", e);
            return;
        }
    };

    let output = f(input);

    let output_json = match serde_json::to_string(&output) {
        Ok(json) => json,
        Err(e) => {
            eprintln!("Failed to serialize output JSON: {}", e);
            return;
        }
    };

    if let Err(e) = io::stdout().write_all(output_json.as_bytes()) {
        eprintln!("Failed to write to stdout: {}", e);
    }
}
