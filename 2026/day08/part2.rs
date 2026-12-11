//! @file part2.rs
//! @brief Generate the updated Word Pass password using an offset-adjusted password start.
//!
//! The Elves use an anticryptographic string extension algorithm to generate a password
//! from a short seed and a set of parameters. The seed provides the initial sequence of
//! letters, while the password start and password length determine which portion of the
//! extended string contains the actual password.
//!
//! The string is extended through a series of steps, starting at step 1. On each step N,
//! take N consecutive letters beginning at the Nth position of the current string,
//! reverse their order, and append them to the end of the string.
//!
//! For this part, the security protocol has changed: before extracting the password,
//! add 100000000000000 to the provided Password start value. Continue extending the
//! string until it contains the entire adjusted password range, then extract the
//! requested number of consecutive letters.
//!
//! Example Input:
//! ```text
//! Seed: abcde
//! Password start: 60
//! Password length: 8
//! ```
//!
//! Example Results:
//! ```text
//! Adjusted password start: 100000000000060
//! Password length: 8
//! ```
//!
//! After extending the seed sufficiently, the 8 letters beginning at position
//! 100000000000060 form the password.
//!
//! Example Output:
//! ```text
//! edebcaac
//! ```
//!
//! The program outputs the updated password using the seed, adjusted password start,
//! and password length provided in the puzzle input.
//!
//! Puzzle Answer: [Password]
//!
//! Build:
//!   ./aoc.sh build 2026 08 2 test run
//!
//! @author [gabrielzschmitz]
//! @date [10/12/2026]
use std::env;
use std::fs;
use std::path::Path;
use std::process;

fn read_values(path: &str) -> Result<(String, usize, usize), String> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("FILE {} UNAVAILABLE! {}", path, error))?;

    let mut lines = contents.lines();

    let seed = lines
        .next()
        .ok_or("Missing seed")?
        .split_once(":")
        .ok_or("Invalid seed format")?
        .1
        .trim()
        .to_string();

    let start: usize = lines
        .next()
        .ok_or("Missing pass start")?
        .split_once(":")
        .ok_or("Invalid pass start format")?
        .1
        .trim()
        .parse()
        .map_err(|error| format!("Invalid pass start: {}", error))?;

    let length: usize = lines
        .next()
        .ok_or("Missing pass length")?
        .split_once(":")
        .ok_or("Invalid pass length format")?
        .1
        .trim()
        .parse()
        .map_err(|error| format!("Invalid pass length: {}", error))?;

    Ok((seed, start, length))
}

fn get_pass_char(seed: &[u8], n: usize, pos: usize, total_len: usize) -> u8 {
    if n == 0 {
        return seed[pos - 1];
    }

    let old_len = total_len - n;

    if pos <= old_len {
        get_pass_char(seed, n - 1, pos, old_len)
    } else {
        let prev_pos = 2 * n + old_len - pos;
        get_pass_char(seed, n - 1, prev_pos, old_len)
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let user_input = args.get(1).cloned().unwrap_or_else(|| "input".to_string());
    let debug = Path::new(&user_input)
        .file_name()
        .and_then(|name| name.to_str())
        == Some("test");

    let (seed, mut start, length) = match read_values(&user_input) {
        Ok(values) => values,
        Err(error) => {
            eprintln!("{}", error);
            process::exit(1);
        }
    };
    start += 100_000_000_000_000usize;

    let mut n: usize = 0;
    let mut len = seed.len();
    while len < start + length - 1 {
        n += 1;
        len += n;
    }

    if debug {
        println!("Answer at step: {}", n);
    }

    let mut total = String::new();

    for pos in start..start + length {
        let c = get_pass_char(seed.as_bytes(), n, pos, len);
        if debug {
            println!("step: {}, pos: {}, char: {}", n, pos, c as char);
        }

        total.push(c as char);
    }

    println!("ANSWER: {}", total);
}
