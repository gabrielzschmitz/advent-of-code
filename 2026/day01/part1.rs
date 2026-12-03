//! @file part1.rs
//! @brief Finding the Three Most Common Container IDs
//!
//! This program analyzes a list of container IDs to identify the three IDs that
//! appear most frequently. Each ID represents a type of supply stored in the
//! containers scattered throughout the old rail network.
//!
//! The input consists of a list of integer IDs, with each line representing one
//! occurrence of an ID. Some IDs may appear multiple times.
//!
//! The program processes the list, counts the frequency of every distinct ID,
//! and identifies the three most common IDs. It then multiplies these three
//! IDs together to determine the final result.
//!
//! Example Input:
//! 57
//! 57
//! 55
//! 57
//! 76
//! 78
//! 57
//! 45
//! 43
//! 78
//! 43
//! 76
//! 43
//! 78
//! 57
//! 45
//! 57
//! 76
//! 43
//! 43
//! 76
//!
//! Example Results:
//! 76 appears 4 times.
//! 57 appears 6 times.
//! 43 appears 5 times.
//!
//! The three most common IDs are:
//! 76, 57, and 43.
//!
//! Example Output:
//! 186276
//!
//! The program outputs the product of the three most frequently occurring IDs
//! in the input list.
//!
//! Puzzle Answer: [Product of the Three Most Common IDs]
//!
//! Build and run with:
//!   ./aoc.sh build 2026 01 1 test run
//!
//! @author [gabrielzschmitz]
//! @date [03/12/2026]

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;
use std::process;

fn read_values(path: &str) -> Result<Vec<u16>, String> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("FILE {} UNAVAILABLE! {}", path, error))?;

    contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.trim()
                .parse::<u16>()
                .map_err(|error| format!("invalid number '{}': {}", line, error))
        })
        .collect()
}

fn multiply_last_n_vec(vector: Vec<u16>, n: usize) -> u64 {
    let mut multi: u64 = 1;

    for value in vector.iter().rev().take(n) {
        multi *= u64::from(*value);
    }

    multi
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let user_input = args.get(1).cloned().unwrap_or_else(|| "input".to_string());
    let debug = Path::new(&user_input)
        .file_name()
        .and_then(|name| name.to_str())
        == Some("test");

    let values: Vec<u16> = match read_values(&user_input) {
        Ok(values) => values,
        Err(error) => {
            eprintln!("{}", error);
            process::exit(1);
        }
    };

    let mut map: HashMap<u16, u16> = HashMap::new();
    for value in values {
        let count = map.get(&value).copied().unwrap_or(0);
        let count = count + 1;

        map.insert(value, count);

        if debug {
            println!("value: {} count: {}", value, count);
        }
    }

    let mut sorted: Vec<_> = map.iter().collect();
    sorted.sort_by_key(|(_, count)| *count);
    let sorted_keys: Vec<u16> = sorted.iter().map(|(key, _)| **key).collect();

    let total: u64 = multiply_last_n_vec(sorted_keys, 3);

    println!("ANSWER: {}", total);
}
