//! @file part2.rs
//! @brief Counting All Squares in the Forest
//!
//! This program analyzes a map of a forest to determine how many squares are
//! formed by trees, including squares whose sides are not parallel to the
//! grid's rows and columns. The map is represented as a grid in which each
//! position contains either a tree (`#`) or empty ground (`.`).
//!
//! A valid square is formed when trees occupy all four corner positions of a
//! square. Unlike Part One, the square may have any orientation, so its sides
//! can be horizontal, vertical, or diagonal relative to the grid.
//!
//! The program examines possible groups of four tree positions and determines
//! whether they form the corners of a square. It must account for both
//! grid-aligned and rotated squares, counting every valid square exactly once
//! regardless of its size or orientation.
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
//! A completely filled 7x7 grid contains 196 squares, including rotated ones.
//!
//! Example Output:
//! 5
//!
//! The program outputs the total number of squares formed by trees in the
//! forest map, including squares at every possible rotation.
//!
//! Puzzle Answer: [Number of Squares Including Rotated Squares]
//!
//! Build and run with:
//!   ./aoc.sh build 2026 03 2 test run
//!
//! @author [gabrielzschmitz]
//! @date [05/12/2026]

use std::collections::HashSet;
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

fn find_squares(map: &[Vec<bool>]) -> usize {
    // Collect all true coordinates (x, y).
    let points: Vec<(i32, i32)> = map
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter_map(move |(x, &b)| b.then_some((x as i32, y as i32)))
        })
        .collect();

    let point_set: HashSet<(i32, i32)> = points.iter().copied().collect();

    let mut squares: HashSet<[(i32, i32); 4]> = HashSet::new();

    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let (ax, ay) = points[i];
            let (bx, by) = points[j];

            let dx = bx - ax;
            let dy = by - ay;

            // Both possible 90-degree rotations.
            for (rx, ry) in [(-dy, dx), (dy, -dx)] {
                let c = (ax + rx, ay + ry);
                let d = (bx + rx, by + ry);

                if point_set.contains(&c) && point_set.contains(&d) {
                    let mut corners = [points[i], points[j], c, d];

                    // Normalize to avoid counting the same square multiple times.
                    corners.sort_unstable();

                    squares.insert(corners);
                }
            }
        }
    }

    squares.len()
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

    let total = find_squares(&map);
    println!("ANSWER: {}", total);
}
