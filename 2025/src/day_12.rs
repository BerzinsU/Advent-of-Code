use std::fs;

#[derive(Debug, Clone)]
struct Grid {
    hash_count: usize,
}

#[derive(Debug, Clone)]
struct Constraint {
    counts: Vec<usize>,
    total_area: usize,
}

fn read_the_input(input: &str) -> (Vec<Grid>, Vec<Constraint>) {
    let mut grids = Vec::new();
    let mut constraints = Vec::new();

    let mut lines = input.lines().peekable();

    // Parse grids section
    while let Some(line) = lines.peek() {
        if line.contains('x') && line.contains(':') {
            // We've reached the constraints section
            break;
        }

        let line = lines.next().unwrap();

        if line.is_empty() {
            continue;
        }

        // Check if this is a grid label (e.g., "0:", "1:")
        if line.ends_with(':') {
            // Read the next 3 lines as the grid pattern
            let mut hash_count = 0;

            for _ in 0..3 {
                if let Some(grid_line) = lines.next() {
                    let row: Vec<char> = grid_line.chars().collect();
                    hash_count += row.iter().filter(|&&c| c == '#').count();
                }
            }

            grids.push(Grid { hash_count });
        }
    }

    // Parse constraints section
    for line in lines {
        if line.is_empty() {
            continue;
        }

        let (dims, nums) = line.split_once(':').unwrap();
        let (w, h) = dims.split_once('x').unwrap();
        let width: usize = w.parse().unwrap();
        let height: usize = h.parse().unwrap();
        let counts: Vec<usize> = nums
            .split_whitespace()
            .map(|n| n.parse().unwrap())
            .collect();
        let total_area = width * height;

        constraints.push(Constraint { counts, total_area });
    }

    (grids, constraints)
}

fn find_all_paths_from_you(input: &str) -> i64 {
    let (grids, constraints) = read_the_input(input);

    let mut result = 0;

    for constraint in &constraints {
        // Calculate total hashes needed
        let total_hashes: usize = constraint
            .counts
            .iter()
            .enumerate()
            .map(|(i, &count)| grids[i].hash_count * count)
            .sum();

        // Check if it fits
        if total_hashes <= constraint.total_area {
            result += 1;
        }
    }

    result
}

pub fn run() {
    use std::time::Instant;

    let input = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/inputs/day_12/input.txt"
    ))
    .unwrap();

    let start = Instant::now();
    let result1 = find_all_paths_from_you(&input);
    println!("Day 12: {} ({:?})", result1, start.elapsed());

    // let start = Instant::now();
    // let result2 = find_all_paths_from_rack(&input);
    // println!("Day 11 Part 2: {} ({:?})", result2, start.elapsed());
}
