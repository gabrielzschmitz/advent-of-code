//! @file part1.rs
//! @brief Calculating the Robot's Total Travel Distance
//!
//! This program simulates a robot following a sequence of colored waypoints
//! arranged in a repeating pattern. The robot starts at a red waypoint and
//! follows a program that specifies the color of each next waypoint it must
//! reach.
//!
//! The waypoints repeat in the following order:
//! red (`r`), orange (`o`), yellow (`y`), green (`g`), blue (`b`), and violet
//! (`v`). For each instruction, the robot moves forward to the very next
//! waypoint matching the indicated color.
//!
//! The distance traveled depends on the robot's current position and the
//! position of the next waypoint with the requested color. After reaching that
//! waypoint, the robot proceeds to the next instruction in the program.
//!
//! The program processes every instruction, calculates the distance traveled
//! for each movement, and accumulates these distances to determine the robot's
//! total travel distance.
//!
//! Example Input:
//! obbvb
//!
//! Example Results:
//! o: travels 1 waypoint.
//! b: travels 3 waypoints.
//! b: travels 6 waypoints.
//! v: travels 1 waypoint.
//! b: travels 5 waypoints.
//!
//! Total distance traveled: 16.
//!
//! Additional Examples:
//! roygbv: 11
//! vbgyor: 30
//! vvvvvv: 35
//!
//! Example Output:
//! 16
//!
//! The program outputs the total distance traveled by the robot after
//! executing its entire sequence of waypoint instructions.
//!
//! Puzzle Answer: [Total Travel Distance]
//!
//! Build and run with:
//!   ./aoc.sh build 2026 02 1 test run
//!
//! @author [gabrielzschmitz]
//! @date [04/12/2026]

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
