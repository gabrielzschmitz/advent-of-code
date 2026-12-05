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

fn read_values(path: &str) -> Result<Vec<u8>, String> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("FILE {} UNAVAILABLE! {}", path, error))?;

    contents
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c {
            'r' => Ok(6),
            'o' => Ok(1),
            'y' => Ok(2),
            'g' => Ok(3),
            'b' => Ok(4),
            'v' => Ok(5),
            _ => Err(format!("invalid character '{}'", c)),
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

    let mut values: Vec<u8> = match read_values(&user_input) {
        Ok(values) => values,
        Err(error) => {
            println!("{}", error);
            process::exit(1);
        }
    };

    values.sort_by_key(|&x| std::cmp::Reverse(x));

    let mut total: u64 = 0;

    //  map = roygbv... 012345...
    let mut map = 0_u64;
    for value in values {
        let step: u64 = value.into();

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
