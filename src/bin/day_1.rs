use std::fs;

const START_POSITION: i32 = 50;
const DIAL_SIZE: i32 = 100;

fn part_1(input: &str) {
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
    println!("Result Part 1: {zeros}");
}

fn part_2(input: &str) {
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
    println!("Result Part 2: {zeros}");
}

fn main() {
    let input = fs::read_to_string("inputs/day_1/input.txt").unwrap();
    part_1(&input);
    part_2(&input);
}
