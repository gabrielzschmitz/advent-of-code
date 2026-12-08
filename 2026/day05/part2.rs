//! @file part2.rs
//! @brief Summing All Numbers Reachable on the Fancy Microwave
//!
//! This program analyzes the buttons available on a fancy microwave to
//! determine every distinct number that can be displayed using any number of
//! button presses, starting from an initial screen value of zero.
//!
//! Each button performs a specific transformation on the displayed number.
//! The available operations include:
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
//! Unlike Part One, there is no limit on the number of button presses.
//! However, the microwave screen can display at most four digits, meaning
//! every reachable value must be between 0 and 9999.
//!
//! If a button operation would produce a value greater than 9999, the
//! operation has no effect and the displayed value remains unchanged.
//! All other operations are applied normally.
//!
//! The program explores the possible values starting from zero, repeatedly
//! applying every available button operation to each newly discovered value.
//! This process continues until no new values can be reached. Since multiple
//! sequences of button presses may produce the same number, each distinct
//! value must be collected only once.
//!
//! After discovering every reachable value, the program adds them together
//! to calculate the final result.
//!
//! Example Input:
//! [9] [*9] [/2] [1->9] [oct] [bksp]
//!
//! Example Results:
//! Starting from zero, the microwave can reach many distinct values using
//! any number of button presses, while never displaying more than four digits.
//!
//! Total sum of all distinct reachable numbers: 35332647.
//!
//! Example Output:
//! 35332647
//!
//! The program outputs the sum of every distinct number that can be displayed
//! by the microwave, regardless of the number of button presses required.
//!
//! Puzzle Answer: [Sum of All Distinct Reachable Numbers]
//!
//! Build and run with:
//!   ./aoc.sh build 2026 05 2 test run
//!
//! @author [gabrielzschmitz]
//! @date [07/12/2026]
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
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

fn execute(current: u64, command: &str) -> u64 {
    match command {
        "oct" => to_oct(current),
        "bksp" => current / 10,

        _ if command.contains("->") => {
            let (x, y) = command.split_once("->").unwrap();
            receives(current, x.parse().unwrap(), y.parse().unwrap())
        }

        _ if command.starts_with('*') => current * command[1..].parse::<u64>().unwrap(),

        _ if command.starts_with('/') => current / command[1..].parse::<u64>().unwrap(),

        _ => current * 10 + command.parse::<u64>().unwrap(),
    }
}

fn explore(
    current: u64,
    sequence: &mut [String],
    commands: &[String],
    results: &mut BTreeMap<u64, Vec<String>>,
) {
    for command in commands {
        let next = execute(current, command);

        if next > 9999 {
            continue;
        }

        match results.entry(next) {
            Entry::Vacant(entry) => {
                let mut next_sequence = sequence.to_vec();
                next_sequence.push(command.clone());

                entry.insert(next_sequence.clone());

                explore(next, &mut next_sequence, commands, results);
            }
            Entry::Occupied(_) => {}
        }
    }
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

    results.insert(0, vec![]);

    explore(0, &mut [], &commands, &mut results);

    for (value, sequence) in results {
        total += value;

        if debug {
            println!("{}: {:?}; total {}", value, sequence, total);
        }
    }

    println!("ANSWER: {}", total);
}
