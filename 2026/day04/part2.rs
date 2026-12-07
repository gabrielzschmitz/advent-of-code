//! @file part2.rs
//! @brief Finding the Three Least Common Container IDs
//!
//! This program analyzes a list of container IDs to identify the three IDs that
//! appear least frequently. Each ID represents a type of supply stored in the
//! containers scattered throughout the old rail network.
//!
//! The input consists of a list of integer IDs, with each line representing one
//! occurrence of an ID. Some IDs may appear multiple times.
//!
//! The program processes the list, counts the frequency of every distinct ID,
//! and identifies the three least common IDs. It then multiplies these three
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
//! 45 appears 2 times.
//! 78 appears 3 times.
//! 55 appears 1 time.
//!
//! The three least common IDs are:
//! 45, 78, and 55.
//!
//! Example Output:
//! 193050
//!
//! The program outputs the product of the three least frequently occurring
//! IDs in the input list.
//!
//! Puzzle Answer: [Product of the Three Least Common IDs]
//!
//! Build and run with:
//!   ./aoc.sh build 2026 01 2 test run
//!
//! @author [gabrielzschmitz]
//! @date [03/12/2026]

use std::env;
use std::fs;
use std::path::Path;
use std::process;

fn read_values(path: &str) -> Result<Vec<String>, String> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("FILE {} UNAVAILABLE! {}", path, error))?;

    contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.trim()
                .parse::<String>()
                .map_err(|error| format!("invalid letter '{}': {}", line, error))
        })
        .collect()
}

fn min_sequence(s: &String) -> usize {
    let n = s.len();

    for len in 1..=n {
        let mut valid: bool = true;
        let mut seq: Vec<u8> = s.as_bytes()[..len].to_vec();

        for i in len..n {
            if s.as_bytes()[i] == b'?' {
                continue;
            }

            if seq[i % len] == b'?' {
                seq[i % len] = s.as_bytes()[i];
                continue;
            }

            if s.as_bytes()[i] != seq[i % len] {
                valid = false;
                break;
            }
        }

        if valid {
            return len;
        }
    }

    n
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let user_input = args.get(1).cloned().unwrap_or_else(|| "input".to_string());
    let debug = Path::new(&user_input)
        .file_name()
        .and_then(|name| name.to_str())
        == Some("test");

    let barcodes: Vec<String> = match read_values(&user_input) {
        Ok(barcodes) => barcodes,
        Err(error) => {
            eprintln!("{}", error);
            process::exit(1);
        }
    };

    let barcode: String = barcodes.join("");
    if debug {
        println!("code: {}", barcode);
    }

    let total: u64 = min_sequence(&barcode).try_into().unwrap();

    println!("ANSWER: {}", total);
}
