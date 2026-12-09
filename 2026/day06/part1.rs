//! @file part1.rs
//! @brief Finding the Light at the Center of the Grid
//!
//! This program analyzes an instruction manual describing the connections
//! between lights in a tangled airfield lighting system. Its goal is to
//! determine the ID of the light located exactly in the middle of the grid.
//!
//! Each line of the input describes one light and the other lights connected
//! to it. The line begins with a light ID, followed by a dash and a
//! comma-separated list of connected light IDs. Connections are bidirectional,
//! meaning that if light A is connected to light B, light B is also connected
//! to light A.
//!
//! The lights form a square grid in which each light is connected to its
//! orthogonally adjacent neighbors (up, down, left, and right). Diagonal
//! connections are not allowed.
//!
//! The program uses the connection information to reconstruct the arrangement
//! of the lights in the grid, assigning coordinates while ensuring that
//! connected lights occupy adjacent positions. Once the arrangement is
//! determined, it identifies the light at the exact center of the grid.
//!
//! Example Input:
//! 7-8
//! 6-9,8
//! 1-4,6
//! 5-7,6,2
//! 9-2,4
//! 3-1
//! 8-3
//!
//! Example Results:
//! The reconstructed grid is:
//!
//! 4--9--2
//! |  |  |
//! 1--6--5
//! |  |  |
//! 3--8--7
//!
//! The light located at the center of the grid is 6.
//!
//! Example Output:
//! 6
//!
//! The program outputs the ID of the light positioned exactly at the center
//! of the reconstructed square grid.
//!
//! Puzzle Answer: [ID of the Center Light]
//!
//! Build and run with:
//!   ./aoc.sh build 2026 06 1 test run
//!
//! @author [gabrielzschmitz]
//! @date [08/12/2026]
use std::collections::{HashMap, VecDeque};
use std::env;
use std::fs;
use std::path::Path;
use std::process;

fn read_values(path: &str) -> Result<HashMap<u16, Vec<u16>>, String> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("FILE {} UNAVAILABLE! {}", path, error))?;

    contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let (first, rest) = line
                .trim()
                .split_once('-')
                .ok_or_else(|| format!("invalid input '{}'", line))?;

            let first = first
                .parse::<u16>()
                .map_err(|error| format!("invalid number '{}': {}", first, error))?;

            let values = rest
                .split(',')
                .map(|value| {
                    value
                        .trim()
                        .parse::<u16>()
                        .map_err(|error| format!("invalid number '{}': {}", value, error))
                })
                .collect::<Result<Vec<u16>, String>>()?;

            Ok((first, values))
        })
        .collect::<Result<HashMap<u16, Vec<u16>>, String>>()
}

fn make_undirected(input: &HashMap<u16, Vec<u16>>) -> HashMap<u16, Vec<u16>> {
    let mut graph: HashMap<u16, Vec<u16>> = HashMap::new();

    for (&vertex, neighbors) in input {
        for &neighbor in neighbors {
            graph.entry(vertex).or_default().push(neighbor);
            graph.entry(neighbor).or_default().push(vertex);
        }
    }

    graph
}

fn bfs(adj: &HashMap<u16, Vec<u16>>, start: u16) -> HashMap<u16, u64> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();

    distances.insert(start, 0);
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        let distance = distances[&current];

        if let Some(neighbors) = adj.get(&current) {
            for &neighbor in neighbors {
                if let std::collections::hash_map::Entry::Vacant(entry) = distances.entry(neighbor)
                {
                    entry.insert(distance + 1);
                    queue.push_back(neighbor);
                }
            }
        }
    }

    distances
}

fn graph_center(adj: &HashMap<u16, Vec<u16>>) -> (Vec<u16>, u64) {
    let mut min_distance = u64::MAX;
    let mut centers = Vec::new();

    for &vertex in adj.keys() {
        let distances = bfs(adj, vertex);

        let max_distance = distances.values().max().copied().unwrap_or(0);

        if max_distance < min_distance {
            min_distance = max_distance;
            centers.clear();
            centers.push(vertex);
        } else if max_distance == min_distance {
            centers.push(vertex);
        }
    }

    (centers, min_distance)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let user_input = args.get(1).cloned().unwrap_or_else(|| "input".to_string());
    let debug = Path::new(&user_input)
        .file_name()
        .and_then(|name| name.to_str())
        == Some("test");

    let light_map: HashMap<u16, Vec<u16>> = match read_values(&user_input) {
        Ok(light_map) => light_map,
        Err(error) => {
            eprintln!("{}", error);
            process::exit(1);
        }
    };

    for (light, wires) in &light_map {
        if debug {
            println!("light: {} connect to: {:?}", light, wires);
        }
    }

    let graph = make_undirected(&light_map);
    let (centers, distance) = graph_center(&graph);

    println!("ANSWER: {:?}", centers);

    if debug {
        println!("Maximum distance: {}", distance);
    }
}
