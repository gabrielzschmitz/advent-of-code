# Advent of Code

Welcome to my Advent of Code repository! This is where I document my journey
through the Advent of Code challenges, year by year. Each directory corresponds
to a specific year, containing the solutions to each day's puzzles.

## Development environment

`shell.nix` provides `g++`, `rustc`, libcurl headers, and `pkg-config`. Enter it
before using `aoc.sh`:

```shell
nix-shell
```

## Using `aoc.sh`

The `aoc.sh` script is a unified interface to compile and run Advent of Code
solutions, run benchmarks, and interact with the Advent of Code website
(fetching input, submitting answers, etc).

### Usage

```shell
./aoc.sh <build|benchmark|aoc> ...
```

### Commands

#### Build and Run Solutions

```shell
./aoc.sh build <year> <day> <part> [input|test] [run]
```

- `<year>`: A 4-digit number specifying the AoC year (e.g., 2024)
- `<day>`: A 2-digit number specifying the day (e.g., 01)
- `<part>`: The part number (1 or 2)
- `[input|test]`: Optional input file type (default: `input`)
- `[run]`: Optional flag to run the compiled solution immediately after building

Example:

```shell
./aoc.sh build 2024 01 1 input run
```

The build tool reads `rust_years` in `build/build.cpp`. Listed years use Rust
sources (`part<N>.rs`) compiled with `rustc --edition 2021`. All other years
use C++ sources (`part<N>.cpp`). Add a year to that array to switch it. The
command format and output binary location stay the same.

Rust example:

```shell
./aoc.sh build 2026 01 1 test run
```

#### Run Benchmarks

```shell
./aoc.sh benchmark <year> <day> <part> [input|test] [runs]
```

- `[runs]`: Number of benchmark runs to perform

Example:

```shell
./aoc.sh benchmark 2024 01 2 test 500
```

#### Interact with Advent of Code

```shell
./aoc.sh aoc <input|prompt|submit> [<year> <day> <part> [input|test] [run]]
```

- If `<year> <day> <part>` are provided, the script first runs the `build` tool
  to generate `aoc_args.tmp`.
- The command then delegates to the AoC tool to perform the requested action:
  - `input`: Fetch puzzle input
  - `prompt`: Fetch puzzle description
  - `submit`: Submit the current answer

Example:

```shell
./aoc.sh aoc submit 2024 01 2 input run
```

This will build the solution, prepare the arguments, and submit the answer to
Advent of Code.

## 2015

<p align="center">
    <img src="./img/2015-calendar.png" alt="2015 Advent of Code Calendar" width="400px">
    <img src="./img/2015-leaderboard.png" alt="2015 Leaderboard" width="400px">
</p>

This directory contains my solutions for the 2015 Advent of Code. It includes
input files, C++ code for both parts of each day's puzzle, and the original
prompts.

## 2023

<p align="center">
    <img src="./img/2023-calendar.png" alt="2023 Advent of Code Calendar" width="400px">
    <img src="./img/2023-leaderboard.png" alt="2023 Leaderboard" width="400px">
</p>

This directory contains my solutions for the 2023 Advent of Code. Each day's
directory has the input files, C++ code for both parts of the puzzles, and the
prompts.

## 2024

<p align="center">
    <img src="./img/2024-calendar.png" alt="2024 Advent of Code Calendar" width="400px">
    <img src="./img/2024-leaderboard.png" alt="2024 Leaderboard" width="400px">
</p>

This directory contains my solutions for the 2024 Advent of Code. Each day's
directory has the input files, C++ code for both parts of the puzzles, and the
prompts.

## 2025

<p align="center">
    <img src="./img/2025-calendar.png" alt="2025 Advent of Code Calendar" width="400px">
    <img src="./img/2025-leaderboard.png" alt="2025 Leaderboard" width="400px">
</p>

This directory contains my solutions for the 2025 Advent of Code. Each day's
directory has the input files, C++ code for both parts of the puzzles, and the
prompts.

## 2026

This directory holds the 2026 Advent of Code solutions in Rust. `day01` is a
sample scaffold with `part1.rs`, `part2.rs`, sample input, test data, and a
placeholder prompt. Replace the placeholder with the real puzzle prompt and
code as the solutions are written.

## License

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file
for more details.
