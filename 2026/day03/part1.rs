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

fn map_to_bool(c: char) -> bool {
    let mut b: bool = false;
    match c {
        '.' => b = false,
        '#' => b = true,
        _ => println!("ERROR"),
    };
    b
}

fn read_values(path: &str) -> Result<Vec<Vec<bool>>, String> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("FILE {} UNAVAILABLE! {}", path, error))?;

    Ok(contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.trim().chars().map(map_to_bool).collect::<Vec<bool>>())
        .collect())
}

fn find_square(map: &[Vec<bool>], x1: usize, x2: usize, y: usize) -> bool {
    let y2 = y + (x2 - x1);

    if y2 >= map.len() || x2 >= map[y2].len() {
        return false;
    }

    map[y][x1] && map[y2][x1] && map[y][x2] && map[y2][x2]
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let user_input = args.get(1).cloned().unwrap_or_else(|| "input".to_string());
    let debug = Path::new(&user_input)
        .file_name()
        .and_then(|name| name.to_str())
        == Some("test");

    let map: Vec<Vec<bool>> = match read_values(&user_input) {
        Ok(map) => map,
        Err(error) => {
            eprintln!("{}", error);
            process::exit(1);
        }
    };

    let mut total: u64 = 0;

    if debug {
        for line in &map {
            for pos in line {
                if debug {
                    match pos {
                        false => print!("0"),
                        true => print!("1"),
                    }
                }
            }
            println!("");
        }
    }

    for (y, line) in map.iter().enumerate() {
        let positions: Vec<usize> = line
            .iter()
            .enumerate()
            .filter_map(|(x, &b)| if b { Some(x) } else { None })
            .collect();

        for (i, &x1) in positions.iter().enumerate() {
            for &x2 in positions.iter().skip(i + 1) {
                if find_square(&map, x1, x2, y) {
                    total += 1;
                }
            }
        }
    }

    println!("ANSWER: {}", total);
}
