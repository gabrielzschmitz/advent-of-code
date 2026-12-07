//! @file part2.rs
//! @brief Finding the Minimum Instructions for the Giant Barcode
//!
//! This program analyzes a document containing a single damaged barcode that
//! has been split across multiple lines. It determines the minimum number of
//! printer instructions required to reproduce the entire barcode.
//!
//! Each character represents one position in the barcode. The six possible
//! colors are red (`r`), orange (`o`), yellow (`y`), green (`g`), blue (`b`),
//! and violet (`v`). Unreadable positions are represented by a question mark
//! (`?`) and can be replaced with any color.
//!
//! Unlike Part One, the input does not represent multiple independent
//! barcodes. All lines belong to one continuous barcode, so every newline
//! must be removed before processing. The resulting string represents the
//! complete barcode that needs to be reprinted.
//!
//! The barcode printer accepts a sequence of color instructions and repeatedly
//! prints that sequence until the required barcode length is reached. Any
//! excess output from the final repetition is cut off automatically.
//!
//! The goal is to find the shortest instruction sequence whose repeated output
//! matches every known color in the giant barcode at its corresponding
//! position. Unknown positions impose no restrictions. Each instruction costs
//! one unit, so the length of the shortest valid sequence is the minimum
//! printing cost.
//!
//! Example Input:
//! rro??
//! ?g
//! ?g???
//! ??r?????
//! ??g?
//! ??
//! yy?v?o
//! ???v
//! b?g??
//! ?y??v?or
//! ????r?o
//! ??
//! ?????
//! ?r??v?r
//!
//! After Removing Newlines:
//! rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r
//!
//! Example Results:
//! Minimum instruction sequence: rrovbrgogryybvro
//!
//! Total instructions required: 16.
//!
//! Example Output:
//! 16
//!
//! The program outputs the minimum number of printer instructions required
//! to reproduce the entire barcode after combining all input lines into one
//! continuous sequence.
//!
//! Puzzle Answer: [Minimum Number of Instructions for the Giant Barcode]
//!
//! Build and run with:
//!   ./aoc.sh build 2026 04 2 test run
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

    let barcode: String = barcodes.join("");
    if debug {
        println!("code: {}", barcode);
    }

    let total: u64 = min_sequence(&barcode).try_into().unwrap();

    println!("ANSWER: {}", total);
}
