use std::fs;
use std::str::Lines;
use std::time::Instant;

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

fn part_1(input: &str) {
    let result = calculate_joltage_for_banks_of_size(input.lines(), 2);
    println!("Result Part 1: {result}");
}

fn part_2(input: &str) {
    let result = calculate_joltage_for_banks_of_size(input.lines(), 12);
    println!("Result Part 2: {result}");
}

fn main() {
    let input = fs::read_to_string("inputs/day_3/input.txt").unwrap();

    let start = Instant::now();
    part_1(&input);
    let duration = start.elapsed();
    println!("Part 1 took: {:?}\n", duration);

    let start = Instant::now();
    part_2(&input);
    let duration = start.elapsed();
    println!("Part 2 took: {:?}", duration);
}
