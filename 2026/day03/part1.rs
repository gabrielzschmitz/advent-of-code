//! @file part1.rs
//! @brief Counting Grid-Aligned Squares in the Forest
//!
//! This program analyzes a map of a forest to determine how many squares are
//! formed by trees. The map is represented as a grid in which each position
//! contains either a tree (`#`) or empty ground (`.`).
//!
//! A valid square is formed when trees occupy all four corners of a square
//! whose sides are parallel to the grid's rows and columns. The trees inside
//! the square do not affect whether it counts; only the four corner positions
//! matter.
//!
//! The program examines possible groups of four tree positions, checking
//! whether they form the corners of a grid-aligned square. Each valid square
//! is counted exactly once, regardless of its size.
//!
//! Example Input:
//! #.#.#
//! .....
//! #.#.#
//! .....
//! #.#.#
//!
//! Example Results:
//! The map contains four small squares and one large square.
//!
//! Total number of squares: 5.
//!
//! Additional Example:
//! A completely filled 5x5 grid contains 30 squares.
//!
//! Example Output:
//! 5
//!
//! The program outputs the total number of grid-aligned squares formed by
//! trees in the forest map.
//!
//! Puzzle Answer: [Number of Grid-Aligned Squares]
//!
//! Build and run with:
//!   ./aoc.sh build 2026 03 1 test run
//!
//! @author [gabrielzschmitz]
//! @date [05/12/2026]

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
