//! Day 01, part 2 — sample Rust solution.
//!
//! Sample puzzle: each input line contains one integer.
//! Square every value, sum the squares, and print `ANSWER: <n>`.
//!
//! Build and run with:
//!   ./aoc.sh build 2026 01 2 test run

use std::env;
use std::fs;
use std::path::Path;
use std::process;

fn read_values(path: &str) -> Result<Vec<i64>, String> {
    let contents =
        fs::read_to_string(path).map_err(|error| format!("FILE {} UNAVAILABLE! {}", path, error))?;

    contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.trim()
                .parse::<i64>()
                .map_err(|error| format!("invalid number '{}': {}", line, error))
        })
        .collect()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let user_input = args.get(1).cloned().unwrap_or_else(|| "input".to_string());
    let debug = Path::new(&user_input)
        .file_name()
        .and_then(|name| name.to_str())
        == Some("test");

    let values = match read_values(&user_input) {
        Ok(values) => values,
        Err(error) => {
            eprintln!("{}", error);
            process::exit(1);
        }
    };

    let mut total = 0_i64;
    for value in values {
        let square = value * value;
        total += square;
        if debug {
            println!("value: {} square: {} total: {}", value, square, total);
        }
    }

    println!("ANSWER: {}", total);
}
