//! @file part1.rs
//! @brief Generate the Word Pass password by extending a seed string and extracting a specified substring.
//!
//! The Elves use an anticryptographic string extension algorithm to generate a password
//! from a short seed and a set of parameters. The seed provides the initial sequence of
//! letters, while the password start and password length determine which portion of the
//! extended string contains the actual password.
//!
//! The string is extended through a series of steps, starting at step 1. On each step N,
//! take N consecutive letters beginning at the Nth position of the current string,
//! reverse their order, and append them to the end of the string.
//!
//! Continue applying these steps until the string contains enough characters to reach
//! the requested password range. Then extract the substring beginning at the specified
//! password start position and containing the specified password length.
//!
//! Example Input:
//! ```text
//! Seed: abcde
//! Password start: 60
//! Password length: 8
//! ```
//!
//! Example Results:
//! ```text
//! Step 1: abcde    -> abcdea
//! Step 2: abcdea   -> abcdeacb
//! Step 3: abcdeacb -> abcdeacbedc
//! ...
//! Step 11: abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd
//!         -> abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc
//! ```
//!
//! After extending the seed sufficiently, the substring beginning at position 60
//! and containing 8 characters is extracted.
//!
//! Example Output:
//! ```text
//! dceacbed
//! ```
//!
//! The program outputs the generated password using the seed and password parameters
//! provided in the puzzle input.
//!
//! Puzzle Answer: [Password]
//!
//! Build:
//!   ./aoc.sh build 2026 08 1 test run
//!
//! @author [gabrielzschmitz]
//! @date [10/12/2026]
use std::env;
use std::fs;
use std::path::Path;
use std::process;

fn read_values(path: &str) -> Result<(String, usize, usize), String> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("FILE {} UNAVAILABLE! {}", path, error))?;

    let mut lines = contents.lines();

    let seed = lines
        .next()
        .ok_or("Missing seed")?
        .split_once(":")
        .ok_or("Invalid seed format")?
        .1
        .trim()
        .to_string();

    let start: usize = lines
        .next()
        .ok_or("Missing pass start")?
        .split_once(":")
        .ok_or("Invalid pass start format")?
        .1
        .trim()
        .parse()
        .map_err(|error| format!("Invalid pass start: {}", error))?;

    let length: usize = lines
        .next()
        .ok_or("Missing pass length")?
        .split_once(":")
        .ok_or("Invalid pass length format")?
        .1
        .trim()
        .parse()
        .map_err(|error| format!("Invalid pass length: {}", error))?;

    Ok((seed, start, length))
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let user_input = args.get(1).cloned().unwrap_or_else(|| "input".to_string());
    let debug = Path::new(&user_input)
        .file_name()
        .and_then(|name| name.to_str())
        == Some("test");

    let (seed, start, length) = match read_values(&user_input) {
        Ok(values) => values,
        Err(error) => {
            eprintln!("{}", error);
            process::exit(1);
        }
    };

    let mut values: Vec<char> = seed.chars().collect();

    let mut step: usize = 1;

    while values.len() < start + length - 1 {
        let s = step - 1;
        let e = s + step;

        if e > values.len() {
            eprintln!("Not enough chars for step {}", step);
            process::exit(1);
        }

        let mut suffix: Vec<char> = values[s..e].to_vec();
        suffix.reverse();

        values.extend(suffix);

        if debug {
            println!("Step {}: {}", step, values.iter().collect::<String>());
        }

        step += 1;
    }

    let total: String = values[start - 1..start + length - 1].iter().collect();

    println!("ANSWER: {}", total);
}
