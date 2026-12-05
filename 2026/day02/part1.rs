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

use std::env;
use std::fs;
use std::path::Path;
use std::process;

fn read_values(path: &str) -> Result<Vec<char>, String> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("FILE {} UNAVAILABLE! {}", path, error))?;

    Ok(contents.chars().filter(|c| !c.is_whitespace()).collect())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let user_input = args.get(1).cloned().unwrap_or_else(|| "input".to_string());
    let debug = Path::new(&user_input)
        .file_name()
        .and_then(|name| name.to_str())
        == Some("test");

    let values: Vec<char> = match read_values(&user_input) {
        Ok(values) => values,
        Err(error) => {
            println!("{}", error);
            process::exit(1);
        }
    };

    let mut total: u64 = 0;

    //  map = roygbv... 012345...
    let mut map = 0_u64;
    for value in values {
        let mut step: u64 = 0;
        match value {
            'r' => step = 0,
            'o' => step = 1,
            'y' => step = 2,
            'g' => step = 3,
            'b' => step = 4,
            'v' => step = 5,
            _ => println!("ERROR"),
        };

        // how many steps to walk
        let cur: u64;
        if map >= step {
            cur = 6 - (map - step);
        } else {
            cur = step - map;
        }

        // adding to total
        total += cur;
        map = (map + cur) % 6;

        if debug {
            println!("input: {}", value);
        }
    }

    println!("ANSWER: {}", total);
}
