//! @file part1.rs
//! @brief Finding the Minimum Instructions to Reprint Barcodes
//!
//! This program analyzes a list of damaged shipping container barcodes and
//! determines the minimum number of printer instructions required to reproduce
//! each one.
//!
//! Each barcode consists of an ordered sequence of six possible colors:
//! red (`r`), orange (`o`), yellow (`y`), green (`g`), blue (`b`), and violet
//! (`v`). Some positions may be unreadable and are represented by a question
//! mark (`?`). These unknown positions can be replaced with any color.
//!
//! The barcode printer accepts a sequence of color instructions and repeatedly
//! prints that sequence until the desired barcode length is reached. If the
//! final repetition extends beyond the required length, the extra colors are
//! simply cut off. The printer's memory is cleared after each barcode, so
//! instructions cannot be reused between different barcodes.
//!
//! The goal is to find the shortest instruction sequence whose repeated output
//! matches every known color in the barcode at its corresponding position.
//! Unknown positions impose no restrictions on the instruction sequence.
//! Each instruction costs one unit, so the minimum sequence length represents
//! the printing cost for that barcode.
//!
//! The program calculates the minimum instruction count for every barcode and
//! sums these values to determine the total cost of reprinting the entire list.
//!
//! Example Input:
//! rgbrgbrgbr
//! ?rv
//! o??v???y
//! ??bg?v??
//! ??b?????
//! ???
//!
//! Example Results:
//! rgbrgbrgbr: 3 instructions (rgb)
//! ?rv:        2 instructions (vr)
//! o??v???y:   5 instructions (ovyvo)
//! ??bg?v??:   4 instructions (bvbg)
//! ??b?????:   1 instruction  (b)
//! ???:        1 instruction  (r)
//!
//! Total instructions required: 16.
//!
//! Example Output:
//! 16
//!
//! The program outputs the sum of the minimum number of printer instructions
//! required to reproduce every barcode in the input list.
//!
//! Puzzle Answer: [Total Minimum Number of Instructions]
//!
//! Build and run with:
//!   ./aoc.sh build 2026 04 1 test run
//!
//! @author [gabrielzschmitz]
//! @date [06/12/2026]

use std::env;
use std::fs;
use std::path::Path;
use std::process;

fn read_values(path: &str) -> Result<Vec<String>, String> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("FILE {} UNAVAILABLE! {}", path, error))?;

    contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.trim()
                .parse::<String>()
                .map_err(|error| format!("invalid letter '{}': {}", line, error))
        })
        .collect()
}

fn min_sequence(s: &String) -> usize {
    let n = s.len();

    for len in 1..=n {
        let mut valid: bool = true;
        let mut seq: Vec<u8> = s.as_bytes()[..len].to_vec();

        for i in len..n {
            if s.as_bytes()[i] == b'?' {
                continue;
            }

            if seq[i % len] == b'?' {
                seq[i % len] = s.as_bytes()[i];
                continue;
            }

            if s.as_bytes()[i] != seq[i % len] {
                valid = false;
                break;
            }
        }

        if valid {
            return len;
        }
    }

    n
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let user_input = args.get(1).cloned().unwrap_or_else(|| "input".to_string());
    let debug = Path::new(&user_input)
        .file_name()
        .and_then(|name| name.to_str())
        == Some("test");

    let barcodes: Vec<String> = match read_values(&user_input) {
        Ok(barcodes) => barcodes,
        Err(error) => {
            eprintln!("{}", error);
            process::exit(1);
        }
    };

    let mut total: u64 = 0;
    for code in barcodes {
        let min: u64 = min_sequence(&code).try_into().unwrap();
        if debug {
            println!("code: {} min: {}", code, min);
        }
        total += min;
    }

    println!("ANSWER: {}", total);
}
