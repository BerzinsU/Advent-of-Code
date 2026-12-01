use std::fs;

const START_POSITION: i32 = 50;
const DIAL_SIZE: i32 = 100;

fn part_1(input: &str) -> i32 {
    let mut dial = START_POSITION;
    let mut zeros = 0;

    for line in input.lines() {
        let (direction, rest) = line.split_at(1);
        let amount: i32 = rest.parse().unwrap();
        if direction == "L" {
            dial = (dial - amount).rem_euclid(DIAL_SIZE);
        } else {
            dial = (dial + amount).rem_euclid(DIAL_SIZE);
        }

        if dial == 0 {
            zeros += 1;
        }
    }
    zeros
}

fn part_2(input: &str) -> i32 {
    let mut dial = START_POSITION;
    let mut zeros = 0;

    for line in input.lines() {
        let (direction, rest) = line.split_at(1);
        let mut amount: i32 = rest.parse().unwrap();

        if direction == "L" {
            amount *= -1;
        }
        dial += amount;

        if dial <= 0 && amount != dial {
            zeros += 1;
        }

        zeros += dial.abs() / DIAL_SIZE;
        dial = dial.rem_euclid(DIAL_SIZE);
    }
    zeros
}

pub fn run() {
    use std::time::Instant;

    let input = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/inputs/day_1/input.txt"
    ))
    .unwrap();

    let start = Instant::now();
    let result = part_1(&input);
    println!("Day 1 Part 1: {} ({:?})", result, start.elapsed());

    let start = Instant::now();
    let result = part_2(&input);
    println!("Day 1 Part 2: {} ({:?})", result, start.elapsed());
}
