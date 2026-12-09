//! @file part2.rs
//! @brief Finding the Coordinates of Light 2026
//!
//! This program reconstructs the arrangement of a tangled airfield lighting
//! system and determines the final coordinates of the light with ID 2026.
//!
//! Each line of the input describes a light and the other lights connected
//! to it. The line begins with a light ID, followed by a dash and a
//! comma-separated list of connected light IDs. Connections are bidirectional,
//! and directly connected lights must occupy orthogonally adjacent positions
//! in the square grid.
//!
//! Unlike Part One, knowing the connections is not enough to determine the
//! correct orientation of the grid. Three reference lights provide the
//! coordinates needed to orient the reconstructed arrangement:
//!
//! - Light 1: (47, 30)
//! - Light 2: (29, 59)
//! - Light 3: (56, 35)
//!
//! The program first reconstructs the grid by assigning coordinates to lights
//! while ensuring that every connection corresponds to positions exactly one
//! unit apart. It then uses the three reference coordinates to determine the
//! correct orientation, including any necessary rotation or reflection.
//!
//! Once the grid has been correctly positioned, the program looks up the
//! coordinates assigned to light 2026.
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
//! Reference coordinates:
//! Light 1: (11, 20)
//! Light 2: (10, 22)
//! Light 3: (12, 20)
//!
//! After reconstructing and correctly orienting the grid, light 7 is located
//! at coordinates (12, 22).
//!
//! Example Output:
//! 12,22
//!
//! The program outputs the coordinates of light 2026 after applying the
//! orientation defined by the three reference lights.
//!
//! Puzzle Answer: [Coordinates of Light 2026]
//!
//! Build and run with:
//!   ./aoc.sh build 2026 06 2 test run
//!
//! @author [gabrielzschmitz]
//! @date [08/12/2026]
use std::collections::{HashMap, VecDeque};
use std::env;
use std::fs;
use std::path::Path;
use std::process;

type Coordinate = (i64, i64);
type Graph = HashMap<u16, Vec<u16>>;
type Candidates = HashMap<u16, Vec<Coordinate>>;
type Assignments = HashMap<u16, Coordinate>;

fn read_values(path: &str) -> Result<Graph, String> {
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

fn make_undirected(input: &Graph) -> Graph {
    let mut graph: Graph = HashMap::new();

    for (&vertex, neighbors) in input {
        graph.entry(vertex).or_default();

        for &neighbor in neighbors {
            let vertex_neighbors = graph.entry(vertex).or_default();

            if !vertex_neighbors.contains(&neighbor) {
                vertex_neighbors.push(neighbor);
            }

            let neighbor_neighbors = graph.entry(neighbor).or_default();

            if !neighbor_neighbors.contains(&vertex) {
                neighbor_neighbors.push(vertex);
            }
        }
    }

    graph
}

fn bfs(adj: &Graph, start: u16) -> HashMap<u16, u64> {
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

fn manhattan(a: Coordinate, b: Coordinate) -> u64 {
    a.0.abs_diff(b.0) + a.1.abs_diff(b.1)
}

// Generate every coordinate that matches the distances
// from all three reference lights.
fn generate_candidates(
    graph: &Graph,
    anchors: [(u16, Coordinate); 3],
) -> Result<Candidates, String> {
    for &(anchor, _) in &anchors {
        if !graph.contains_key(&anchor) {
            return Err(format!("Anchor light {} is missing from the graph", anchor));
        }
    }

    let d1 = bfs(graph, anchors[0].0);
    let d2 = bfs(graph, anchors[1].0);
    let d3 = bfs(graph, anchors[2].0);

    let (x1, y1) = anchors[0].1;
    let (x2, y2) = anchors[1].1;
    let (x3, y3) = anchors[2].1;

    let mut candidates: Candidates = HashMap::new();

    for &light in graph.keys() {
        let dist1 = *d1
            .get(&light)
            .ok_or_else(|| format!("Light {} unreachable from anchor 1", light))?;

        let dist2 = *d2
            .get(&light)
            .ok_or_else(|| format!("Light {} unreachable from anchor 2", light))?;

        let dist3 = *d3
            .get(&light)
            .ok_or_else(|| format!("Light {} unreachable from anchor 3", light))?;

        let radius =
            i64::try_from(dist1).map_err(|_| "Distance exceeds coordinate range".to_string())?;

        let dist2 =
            i64::try_from(dist2).map_err(|_| "Distance exceeds coordinate range".to_string())?;

        let dist3 =
            i64::try_from(dist3).map_err(|_| "Distance exceeds coordinate range".to_string())?;

        let mut positions = Vec::new();

        // Enumerate the perimeter around anchor 1.
        for dx in -radius..=radius {
            let remaining = radius - dx.abs();

            for dy in [-remaining, remaining] {
                let coordinate = (x1 + dx, y1 + dy);
                let (x, y) = coordinate;

                let matches_anchor2 = (x - x2).abs() + (y - y2).abs() == dist2;

                let matches_anchor3 = (x - x3).abs() + (y - y3).abs() == dist3;

                if matches_anchor2 && matches_anchor3 && !positions.contains(&coordinate) {
                    positions.push(coordinate);
                }
            }
        }

        if positions.is_empty() {
            return Err(format!(
                "No possible coordinates for light {} (distances: {}, {}, {})",
                light, radius, dist2, dist3
            ));
        }

        positions.sort_unstable();
        candidates.insert(light, positions);
    }

    // The anchor coordinates are known, so they are not choices.
    for &(anchor, coordinate) in &anchors {
        candidates.insert(anchor, vec![coordinate]);
    }

    Ok(candidates)
}

// Check whether a coordinate is compatible with all
// assignments already made.
fn is_valid(
    light: u16,
    coordinate: Coordinate,
    graph: &Graph,
    assignments: &Assignments,
    occupied: &HashMap<Coordinate, u16>,
) -> bool {
    // No two lights can occupy the same coordinate.
    if occupied.contains_key(&coordinate) {
        return false;
    }

    // Every already-assigned neighbor must be one unit away.
    if let Some(neighbors) = graph.get(&light) {
        for _ in neighbors {
            if graph.get(&light).is_some_and(|neighbors| {
                neighbors.iter().any(|neighbor| {
                    assignments
                        .get(neighbor)
                        .is_some_and(|&neighbor_coordinate| {
                            manhattan(coordinate, neighbor_coordinate) != 1
                        })
                })
            }) {
                return false;
            }
        }
    }

    true
}

fn solve_coordinates(
    graph: &Graph,
    candidates: &Candidates,
    assignments: &mut Assignments,
    occupied: &mut HashMap<Coordinate, u16>,
) -> bool {
    if assignments.len() == graph.len() {
        return true;
    }

    let mut best_light = None;
    let mut best_positions = Vec::new();

    // Find the unassigned light with the smallest valid domain.
    let mut lights: Vec<u16> = graph.keys().copied().collect();
    lights.sort_unstable();

    for light in lights {
        if assignments.contains_key(&light) {
            continue;
        }

        let Some(domain) = candidates.get(&light) else {
            return false;
        };

        let valid_positions: Vec<Coordinate> = domain
            .iter()
            .copied()
            .filter(|&coordinate| is_valid(light, coordinate, graph, assignments, occupied))
            .collect();

        // No possible position means this branch is impossible.
        if valid_positions.is_empty() {
            return false;
        }

        if best_light.is_none() || valid_positions.len() < best_positions.len() {
            best_light = Some(light);
            best_positions = valid_positions;
        }
    }

    let Some(light) = best_light else {
        return false;
    };

    for coordinate in best_positions {
        assignments.insert(light, coordinate);
        occupied.insert(coordinate, light);

        if solve_coordinates(graph, candidates, assignments, occupied) {
            return true;
        }

        // This assignment did not lead to a solution.
        assignments.remove(&light);
        occupied.remove(&coordinate);
    }

    false
}

fn find_coordinates(graph: &Graph, anchors: [(u16, Coordinate); 3]) -> Result<Assignments, String> {
    let candidates = generate_candidates(graph, anchors)?;

    let mut assignments: Assignments = HashMap::new();
    let mut occupied: HashMap<Coordinate, u16> = HashMap::new();

    // Start with the three known anchor positions.
    for &(light, coordinate) in &anchors {
        if let Some(&other_light) = occupied.get(&coordinate) {
            return Err(format!(
                "Anchors {} and {} have the same coordinate {:?}",
                light, other_light, coordinate
            ));
        }

        assignments.insert(light, coordinate);
        occupied.insert(coordinate, light);
    }

    if !solve_coordinates(graph, &candidates, &mut assignments, &mut occupied) {
        return Err("No consistent coordinate arrangement found".to_string());
    }

    Ok(assignments)
}

fn print_matrix(coordinates: &Assignments) {
    let min_x = coordinates.values().map(|(x, _)| *x).min().unwrap();
    let max_x = coordinates.values().map(|(x, _)| *x).max().unwrap();

    let min_y = coordinates.values().map(|(_, y)| *y).min().unwrap();
    let max_y = coordinates.values().map(|(_, y)| *y).max().unwrap();

    let mut matrix = HashMap::new();

    for (&light, &(x, y)) in coordinates {
        matrix.insert((x, y), light);
    }

    println!("\nReconstructed matrix:");

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            match matrix.get(&(x, y)) {
                Some(light) => print!("{:>4}", light),
                None => print!("{:>4}", "."),
            }
        }

        println!();
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let user_input = args.get(1).cloned().unwrap_or_else(|| "input".to_string());

    let debug = Path::new(&user_input)
        .file_name()
        .and_then(|name| name.to_str())
        == Some("test");

    let light_map = match read_values(&user_input) {
        Ok(light_map) => light_map,
        Err(error) => {
            eprintln!("{}", error);
            process::exit(1);
        }
    };

    let graph = make_undirected(&light_map);

    // Reference coordinates.
    let anchors = if debug {
        [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]
    } else {
        [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]
    };

    let coordinates = match find_coordinates(&graph, anchors) {
        Ok(coordinates) => coordinates,
        Err(error) => {
            eprintln!("{}", error);
            process::exit(1);
        }
    };

    if debug {
        print_matrix(&coordinates);
    }

    match coordinates.get(&2026) {
        Some((x, y)) => println!("ANSWER: {},{}", x, y),
        None => eprintln!("Light 2026 not found!"),
    }
}
