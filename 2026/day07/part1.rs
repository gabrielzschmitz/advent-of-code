//! @file part1.rs
//! @brief Finding the Emergency Backup Shovel
//!
//! This program analyzes a collection of location instructions to determine
//! the coordinates of the emergency backup shovel (`SHOVEL`).
//!
//! Each location is identified by a unique sequence of capital letters and
//! can be described using one of three types of instructions:
//!
//! - `X is at 123,456`: Assigns absolute coordinates to location X.
//! - `Y is -2,+8 from X`: Defines location Y relative to location X by adding
//!   the specified horizontal and vertical offsets.
//! - `Z is between X and Y`: Defines location Z as the exact midpoint between
//!   locations X and Y, calculated by averaging their respective coordinates.
//!
//! The instructions may reference locations whose coordinates are not yet
//! known. Therefore, the program must resolve dependencies by processing
//! instructions whenever the coordinates of their referenced locations become
//! available. This continues until the required location can be determined.
//!
//! The input may contain many unrelated instructions describing other
//! locations. Only the dependencies necessary to calculate the coordinates
//! of `SHOVEL` need to be resolved.
//!
//! Example Input:
//! A is at 10606,13707
//! B is +17,-161 from A
//! C is -91,+60 from D
//! E is at 10379,13888
//! G is +0,-0 from H
//! SHOVEL is between F and C
//! F is at 9960,13817
//! D is between E and B
//!
//! Example Results:
//! B = (10623,13546)
//! D = (10501,13717)
//! C = (10410,13777)
//! SHOVEL = (10185,13797)
//!
//! Example Output:
//! 10185,13797
//!
//! The program outputs the final horizontal and vertical coordinates of the
//! emergency backup shovel.
//!
//! Puzzle Answer: [SHOVEL Coordinates]
//!
//! Build and run with:
//!   ./aoc.sh build 2026 07 1 test run
//!
//! @author [gabrielzschmitz]
//! @date [9/12/2026]
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;
use std::process;
use std::process::exit;

fn parse_coord(value: &str) -> Result<(i32, i32), String> {
    let (x, y) = value
        .trim()
        .split_once(',')
        .ok_or_else(|| format!("INVALID COORDS: {}", value))?;

    Ok((
        x.trim().parse::<i32>().map_err(|e| e.to_string())?,
        y.trim().parse::<i32>().map_err(|e| e.to_string())?,
    ))
}

fn read_values(path: &str) -> Result<HashMap<String, (i32, i32)>, String> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("FILE {} UNAVAILABLE! {}", path, error))?;

    let mut map = HashMap::new();
    let mut pending = Vec::new();

    for line in contents.lines().filter(|line| !line.trim().is_empty()) {
        let (name, value) = line
            .trim()
            .split_once(" is ")
            .ok_or_else(|| format!("INVALID INSTRUCT: {}", line))?;

        let name = name.to_string();

        if let Some(value) = value.strip_prefix("at ") {
            map.insert(name, parse_coord(value)?);
        } else if let Some(value) = value.strip_prefix("between ") {
            let (u, v) = value
                .split_once(" and ")
                .ok_or_else(|| format!("INVALID INSTRUCT: {}", line))?;

            pending.push((name, u.to_string(), Some(v.to_string()), (0, 0)));
        } else if let Some((offset, reference)) = value.split_once(" from ") {
            pending.push((name, reference.to_string(), None, parse_coord(offset)?));
        } else {
            return Err(format!("UNKNOWN INSTRUCT: {}", line));
        }
    }

    while !pending.is_empty() {
        let previous_len = pending.len();
        let mut remaining = Vec::new();

        for (name, u, v, (dx, dy)) in pending {
            let position = if let Some(v) = v.as_deref() {
                match (map.get(&u), map.get(v)) {
                    (Some(&(ux, uy)), Some(&(vx, vy))) => {
                        Some((ux - (ux - vx) / 2, uy - (uy - vy) / 2))
                    }
                    _ => None,
                }
            } else {
                map.get(&u).map(|&(x, y)| (x + dx, y + dy))
            };

            if let Some(position) = position {
                map.insert(name, position);
            } else {
                remaining.push((name, u, v, (dx, dy)));
            }
        }

        if remaining.len() == previous_len {
            for (name, _, _, _) in remaining {
                map.insert(name, (0, 0));
            }
            break;
        }

        pending = remaining;
    }

    Ok(map)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let user_input = args.get(1).cloned().unwrap_or_else(|| "input".to_string());
    let debug = Path::new(&user_input)
        .file_name()
        .and_then(|name| name.to_str())
        == Some("test");

    let values: HashMap<String, (i32, i32)> = match read_values(&user_input) {
        Ok(values) => values,
        Err(error) => {
            eprintln!("{}", error);
            process::exit(1);
        }
    };

    if debug {
        for (name, (x, y)) in &values {
            println!("{}: {},{}", name, x, y);
        }
    }

    let (x, y) = match values.get("SHOVEL") {
        Some(position) => position,
        None => {
            eprintln!("SHOVEL NOT FOUND");
            exit(1);
        }
    };

    println!("ANSWER: {},{}", x, y);
}
