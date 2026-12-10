//! @file part2.rs
//! @brief Finding the Buried Barrel of Quantum Uncertainty
//!
//! This program analyzes a collection of location instructions to determine
//! the coordinates of the giant `X` under which the barrel of quantum
//! uncertainty was buried.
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
//! known. The program must resolve these dependencies by processing
//! instructions whenever the coordinates of their referenced locations become
//! available. This continues until the coordinates of the required location
//! can be determined.
//!
//! Unlike Part One, the target location is now `X`, representing the giant
//! marking above the buried barrel of quantum uncertainty, rather than the
//! emergency backup shovel (`SHOVEL`).
//!
//! The input may contain many unrelated instructions, so the program must
//! follow the relevant location dependencies to determine the coordinates of
//! `X`.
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
//! The example instructions do not define a location named `X`.
//!
//! Example Output:
//! [X coordinate]
//!
//! The program outputs the horizontal and vertical coordinates of the giant
//! `X` marking the burial location.
//!
//! Puzzle Answer: [X Coordinates]
//!
//! Build and run with:
//!   ./aoc.sh build 2026 07 2 test run
//!
//! @author [gabrielzschmitz]
//! @date [9/12/2026]
use nalgebra::DMatrix;
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::Path;
use std::process;

#[derive(Debug, Clone)]
enum Constraint {
    Between(String, String),
    Offset(String, f64, f64),
}

fn parse_coord(value: &str) -> Result<(f64, f64), String> {
    let (x, y) = value
        .trim()
        .split_once(',')
        .ok_or_else(|| format!("INVALID COORDS: {}", value))?;

    Ok((
        x.trim().parse::<f64>().map_err(|e| e.to_string())?,
        y.trim().parse::<f64>().map_err(|e| e.to_string())?,
    ))
}

fn read_values(
    path: &str,
) -> Result<
    (
        HashMap<String, Vec<Constraint>>,
        HashMap<String, (f64, f64)>,
    ),
    String,
> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("FILE {} UNAVAILABLE! {}", path, error))?;

    let mut instructions: HashMap<String, Vec<Constraint>> = HashMap::new();
    let mut locations = HashMap::new();

    for line in contents.lines().filter(|line| !line.trim().is_empty()) {
        let (name, value) = line
            .trim()
            .split_once(" is ")
            .ok_or_else(|| format!("INVALID INSTRUCT: {}", line))?;

        let name = name.to_string();

        if let Some(value) = value.strip_prefix("at ") {
            locations.insert(name, parse_coord(value)?);
        } else if let Some(value) = value.strip_prefix("between ") {
            let (first, second) = value
                .split_once(" and ")
                .ok_or_else(|| format!("INVALID INSTRUCT: {}", line))?;

            instructions
                .entry(name)
                .or_default()
                .push(Constraint::Between(first.to_string(), second.to_string()));
        } else if let Some((offset, reference)) = value.split_once(" from ") {
            let (dx, dy) = parse_coord(offset)?;

            instructions
                .entry(name)
                .or_default()
                .push(Constraint::Offset(reference.to_string(), dx, dy));
        } else {
            return Err(format!("UNKNOWN INSTRUCT: {}", line));
        }
    }

    Ok((instructions, locations))
}

fn find_relevant_variables(
    instructions: &HashMap<String, Vec<Constraint>>,
    required: &[&str],
) -> HashSet<String> {
    let mut needed: HashSet<String> = required.iter().map(|name| name.to_string()).collect();

    loop {
        let previous_len = needed.len();

        for (name, constraints) in instructions {
            let mut connected = HashSet::new();

            connected.insert(name.clone());

            for constraint in constraints {
                match constraint {
                    Constraint::Between(first, second) => {
                        connected.insert(first.clone());
                        connected.insert(second.clone());
                    }

                    Constraint::Offset(reference, _, _) => {
                        connected.insert(reference.clone());
                    }
                }
            }

            if !connected.is_disjoint(&needed) {
                needed.extend(connected);
            }
        }

        if needed.len() == previous_len {
            break;
        }
    }

    needed
}

fn solve_system(
    instructions: &HashMap<String, Vec<Constraint>>,
    locations: &HashMap<String, (f64, f64)>,
    variables: &HashSet<String>,
    target: &str,
) -> Result<(f64, f64), String> {
    // Sort variables for deterministic indexing.
    let mut names: Vec<String> = variables.iter().cloned().collect();
    names.sort();

    let index: HashMap<String, usize> = names
        .iter()
        .enumerate()
        .map(|(i, name)| (name.clone(), i))
        .collect();

    // Count all equations.
    let equation_count = locations
        .keys()
        .filter(|name| variables.contains(*name))
        .count()
        + instructions
            .iter()
            .filter(|(name, _)| variables.contains(*name))
            .map(|(_, constraints)| constraints.len())
            .sum::<usize>();

    let variable_count = names.len();

    let mut matrix = DMatrix::<f64>::zeros(equation_count, variable_count);

    let mut values = DMatrix::<f64>::zeros(equation_count, 2);

    let mut row = 0;

    for name in &names {
        let current = index[name];

        // Known coordinates:
        // A = (x, y)
        if let Some(&(x, y)) = locations.get(name) {
            matrix[(row, current)] = 1.0;

            values[(row, 0)] = x;
            values[(row, 1)] = y;

            row += 1;
        }

        if let Some(constraints) = instructions.get(name) {
            for constraint in constraints {
                match constraint {
                    Constraint::Between(first, second) => {
                        // 2A - B - C = 0

                        matrix[(row, current)] = 2.0;

                        matrix[(row, index[first])] = -1.0;
                        matrix[(row, index[second])] = -1.0;
                    }

                    Constraint::Offset(reference, dx, dy) => {
                        // A - B = (dx, dy)

                        matrix[(row, current)] = 1.0;

                        matrix[(row, index[reference])] = -1.0;

                        values[(row, 0)] = *dx;
                        values[(row, 1)] = *dy;
                    }
                }

                row += 1;
            }
        }
    }

    // Solve both coordinate dimensions simultaneously using SVD.
    let svd = matrix.svd(true, true);

    let result = svd
        .solve(&values, 1e-12)
        .map_err(|error| format!("SOLVING FAILED: {}", error))?;

    let target_index = *index
        .get(target)
        .ok_or_else(|| format!("{} NOT FOUND", target))?;

    Ok((result[(target_index, 0)], result[(target_index, 1)]))
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let user_input = args.get(1).cloned().unwrap_or_else(|| "input".to_string());

    let debug = Path::new(&user_input)
        .file_name()
        .and_then(|name| name.to_str())
        == Some("test");

    let (instructions, locations) = match read_values(&user_input) {
        Ok(values) => values,
        Err(error) => {
            eprintln!("{}", error);
            process::exit(1);
        }
    };

    let required = ["X"];

    let relevant = find_relevant_variables(&instructions, &required);

    let (x, y) = match solve_system(&instructions, &locations, &relevant, "X") {
        Ok(position) => position,
        Err(error) => {
            eprintln!("{}", error);
            process::exit(1);
        }
    };

    if debug {
        println!("RELEVANT VARIABLES: {}", relevant.len());
        println!("KNOWN LOCATIONS: {}", locations.len());
    }

    println!("ANSWER: {},{}", x.round() as i64, y.round() as i64);
}
