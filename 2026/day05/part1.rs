//! @file part1.rs
//! @brief Summing All Numbers Reachable on the Fancy Microwave
//!
//! This program analyzes the buttons available on a fancy microwave to
//! determine every distinct number that can be displayed after at most three
//! button presses, starting from an initial screen value of zero.
//!
//! Unlike a normal microwave, each button performs a specific transformation
//! on the displayed number. The available operations include:
//!
//! - [A]: Appends the digits of A to the displayed value. If the current value
//!   is zero, it is replaced by A.
//! - [*A]: Multiplies the displayed value by A.
//! - [/A]: Divides the displayed value by A, rounding down.
//! - [A->B]: Replaces every occurrence of digit A with digit B.
//! - [oct]: Converts the displayed value into its octal representation.
//! - [bksp]: Removes the rightmost digit, producing zero if only one digit
//!   remains.
//!
//! The program starts with the value zero and explores all possible sequences
//! of button presses, applying each available operation to the current value.
//! It considers sequences containing zero, one, two, or three presses.
//!
//! Since different button sequences may produce the same number, each
//! reachable value must be counted only once. After collecting all distinct
//! reachable numbers, the program adds them together to calculate the final
//! result.
//!
//! Example Input:
//! [9] [*9] [/2] [1->9] [oct] [bksp]
//!
//! Example Results:
//! Some reachable values include:
//! 0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89,
//! 99, 119, 121, 143, 729, 819, 891, 999.
//!
//! Total distinct reachable numbers: 23.
//!
//! Sum of all distinct reachable numbers: 4268.
//!
//! Example Output:
//! 4268
//!
//! The program outputs the sum of every distinct number that can be displayed
//! using at most three button presses.
//!
//! Puzzle Answer: [Sum of All Distinct Reachable Numbers]
//!
//! Build and run with:
//!   ./aoc.sh build 2026 05 1 test run
//!
//! @author [gabrielzschmitz]
//! @date [07/12/2026]
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::Path;
use std::process;

fn read_values(path: &str) -> Result<Vec<String>, String> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("FILE {} UNAVAILABLE! {}", path, error))?;

    let list: Vec<String> = contents
        .split("[")
        .skip(1)
        .map(|s| s.split("]").next().unwrap())
        .map(String::from)
        .collect();

    Ok(list)
}

fn receives(mut current: u64, x: u64, y: u64) -> u64 {
    let mut res = 0;
    let mut mult = 1;

    while current / 10 > 0 {
        let remain = current % 10;

        res += if remain == x { y } else { remain } * mult;

        mult *= 10;
        current /= 10;
    }

    res += if current == x { y } else { current } * mult;

    res
}

fn to_oct(mut current: u64) -> u64 {
    let octal = format!("{current:o}");
    current = octal.parse::<u64>().unwrap();
    current
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let user_input = args.get(1).cloned().unwrap_or_else(|| "input".to_string());
    let debug = Path::new(&user_input)
        .file_name()
        .and_then(|name| name.to_str())
        == Some("test");

    let commands: Vec<String> = match read_values(&user_input) {
        Ok(commands) => commands,
        Err(error) => {
            eprintln!("{}", error);
            process::exit(1);
        }
    };

    let mut total: u64 = 0;

    let mut results: BTreeMap<u64, Vec<String>> = BTreeMap::new();

    // Include the empty sequence.
    results.insert(0, vec![]);

    for i in 0..commands.len() {
        for j in 0..commands.len() {
            for k in 0..commands.len() {
                let sequences = [
                    vec![commands[i].clone()],
                    vec![commands[i].clone(), commands[j].clone()],
                    vec![
                        commands[i].clone(),
                        commands[j].clone(),
                        commands[k].clone(),
                    ],
                ];

                for sequence in sequences {
                    let mut current = 0u64;

                    for command in &sequence {
                        current = match command.as_str() {
                            "oct" => to_oct(current),
                            "bksp" => current / 10,

                            _ if command.contains("->") => {
                                let (x, y) = command.split_once("->").unwrap();
                                receives(current, x.parse().unwrap(), y.parse().unwrap())
                            }

                            _ if command.starts_with('*') => {
                                current * command[1..].parse::<u64>().unwrap()
                            }

                            _ if command.starts_with('/') => {
                                current / command[1..].parse::<u64>().unwrap()
                            }

                            _ => current * 10 + command.parse::<u64>().unwrap(),
                        };
                    }

                    results.entry(current).or_insert(sequence);
                }
            }
        }
    }

    for (value, sequence) in results {
        total += value;
        if debug {
            println!("{}: {:?}; total {}", value, sequence, total);
        }
    }

    println!("ANSWER: {}", total);
}
