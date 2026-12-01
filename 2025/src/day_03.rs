use std::fs;
use std::str::Lines;

fn parse_batteries(line: &str) -> Vec<u8> {
    line.as_bytes().iter().map(|&b| b & 0x0F).collect()
}

fn calculate_joltage_for_banks_of_size(batteries: Lines<'_>, size: usize) -> i64 {
    let mut total_joltage: i64 = 0;
    for line in batteries {
        let batteries: Vec<u8> = parse_batteries(line);

        let mut largest_joltage: u8 = 0;
        let mut largest_joltage_idx = 0;

        let mut backstop = size;
        let mut new_package: Vec<u8> = vec![];

        for _ in 0..size {
            let mut largest_local_joltage_idx = 0;
            for (i, battery) in batteries[largest_joltage_idx..=(batteries.len() - backstop)]
                .iter()
                .enumerate()
            {
                if *battery > largest_joltage {
                    largest_joltage = *battery;
                    largest_local_joltage_idx = i;
                }
            }
            new_package.push(largest_joltage);
            largest_joltage = 0;
            largest_joltage_idx += largest_local_joltage_idx + 1;
            backstop -= 1;
        }

        let package_joltage: i64 = new_package
            .iter()
            .map(|n| n.to_string())
            .collect::<String>()
            .parse()
            .unwrap();
        total_joltage += package_joltage;
    }
    total_joltage
}

pub fn run() {
    use std::time::Instant;

    let input = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/inputs/day_3/input.txt"
    ))
    .unwrap();

    let start = Instant::now();
    let result = calculate_joltage_for_banks_of_size(input.lines(), 2);
    println!("Day 3 Part 1: {} ({:?})", result, start.elapsed());

    let start = Instant::now();
    let result = calculate_joltage_for_banks_of_size(input.lines(), 12);
    println!("Day 3 Part 2: {} ({:?})", result, start.elapsed());
}
