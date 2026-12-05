//! @file part2.rs
//! @brief Maximizing the Robot's Total Travel Distance
//!
//! This program rearranges a sequence of colored waypoint instructions to
//! maximize the total distance traveled by a robot moving along a repeating
//! pattern of colored waypoints.
//!
//! The waypoints repeat in the following order: red (`r`), orange (`o`),
//! yellow (`y`), green (`g`), blue (`b`), and violet (`v`). The robot starts
//! at a red waypoint, and each instruction moves it forward to the next
//! waypoint matching the indicated color.
//!
//! Unlike Part One, the instructions may be rearranged, but their quantities
//! must remain unchanged. At each step, the robot should use the remaining
//! instruction that produces the greatest possible movement from its current
//! position. This means selecting the color whose next matching waypoint is
//! farthest ahead, then removing that instruction from the available options.
//!
//! The program repeatedly selects the best available instruction, calculates
//! the resulting movement distance, updates the robot's position, and
//! accumulates the distances until every instruction has been used.
//!
//! Example Input:
//! rybryb
//!
//! Example Results:
//! The instructions can be rearranged into:
//! rrbbyy
//!
//! r: travels 6 waypoints.
//! r: travels 6 waypoints.
//! b: travels 4 waypoints.
//! b: travels 6 waypoints.
//! y: travels 4 waypoints.
//! y: travels 6 waypoints.
//!
//! Total distance traveled: 32.
//!
//! Additional Examples:
//! vrvbvg: 33 (rearranged into rvvvbg)
//! groovyyoyo: 55
//! roygbvroygbvroygbv: 103
//!
//! Example Output:
//! 32
//!
//! The program outputs the maximum total distance the robot can travel after
//! rearranging the original instructions according to the Elves' strategy.
//!
//! Puzzle Answer: [Maximum Total Travel Distance]
//!
//! Build and run with:
//!   ./aoc.sh build 2026 02 2 test run
//!
//! @author [gabrielzschmitz]
//! @date [04/12/2026]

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
