use std::fs;
use std::time::Instant;

fn do_cephalopod_math(input: &str) -> i64 {
    let mut checksum: i64 = 0;
    let lines: Vec<Vec<&str>> = input
        .lines()
        .map(|line| line.split_whitespace().collect())
        .collect();

    for idx in 0..lines[0].len() {
        let numbers: Vec<i64> = lines[..lines.len() - 1]
            .iter()
            .map(|row| row[idx].parse().unwrap())
            .collect();

        let op: char = lines[lines.len() - 1][idx].parse().unwrap();

        if op == '+' {
            checksum += numbers.iter().sum::<i64>();
        } else {
            checksum += numbers.iter().product::<i64>();
        }
    }

    checksum
}

fn do_real_cephalopod_math(input: &str) -> i64 {
    let mut checksum: i64 = 0;
    let lines: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.chars().rev().collect())
        .collect();

    let mut numbers = Vec::<i64>::new();
    for idx in 0..lines[0].len() {
        if lines.iter().all(|row| row[idx].is_whitespace()) {
            continue;
        }

        numbers.push(
            lines[..lines.len() - 1]
                .iter()
                .map(|row| row[idx])
                .collect::<String>()
                .trim()
                .parse()
                .unwrap(),
        );

        let op: char = lines[lines.len() - 1][idx];
        if op == ' ' {
            continue;
        }

        if op == '+' {
            checksum += numbers.iter().sum::<i64>();
        } else if op == '*' {
            checksum += numbers.iter().product::<i64>();
        }
        numbers = vec![];
    }

    checksum
}

fn part_1(input: &str) {
    let start = Instant::now();
    let checksum = do_cephalopod_math(input);
    let duration = start.elapsed();
    println!("Part 1 took: {:?}\n", duration);

    println!("Result Part 1: {checksum}\n");
}

fn part_2(input: &str) {
    let start = Instant::now();
    let checksum = do_real_cephalopod_math(input);
    let duration = start.elapsed();
    println!("Part 2 took: {:?}\n", duration);

    println!("Result Part 2: {checksum}\n");
}

fn main() {
    let input = fs::read_to_string("inputs/day_6/input.txt").unwrap();

    part_1(&input);

    part_2(&input);
}
