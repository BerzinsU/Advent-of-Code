use std::fs;
use std::time::Instant;

const START_CHAR: char = 'S';
const SPLITTER_CHAR: char = '^';

fn split_the_beam(input: &str) -> i64 {
    let mut splits: i64 = 0;

    let lines: Vec<&str> = input.lines().collect();

    let width = lines[0].len();
    let mut beam_columns: Vec<usize> = vec![0; width];

    let start = lines[0].find(START_CHAR).unwrap();
    beam_columns[start] = 1;

    for line in &lines[1..] {
        for (splitter, cell) in line.char_indices() {
            if cell == SPLITTER_CHAR && beam_columns[splitter] >= 1 {
                if splitter > 0 {
                    beam_columns[splitter - 1] = 1;
                }
                if splitter < width - 1 {
                    beam_columns[splitter + 1] = 1;
                }
                splits += 1;
                beam_columns[splitter] = 0;
            }
        }
    }

    splits
}

fn track_the_beam(input: &str) -> i64 {
    let lines: Vec<&str> = input.lines().collect();

    let width = lines[0].len();
    let mut beam_columns: Vec<usize> = vec![0; width];

    let start = lines[0].find(START_CHAR).unwrap();
    beam_columns[start] = 1;

    let mut new_beams = vec![0; width];

    for line in &lines[1..] {
        new_beams.copy_from_slice(&beam_columns);
        for (splitter, cell) in line.char_indices() {
            if cell == SPLITTER_CHAR && beam_columns[splitter] >= 1 {
                if splitter > 0 {
                    new_beams[splitter - 1] += beam_columns[splitter];
                }
                if splitter < width - 1 {
                    new_beams[splitter + 1] += beam_columns[splitter];
                }
                new_beams[splitter] = 0;
            }
        }

        std::mem::swap(&mut beam_columns, &mut new_beams);
    }

    beam_columns.iter().sum::<usize>() as i64
}

fn part_1(input: &str) {
    let start = Instant::now();
    let result = split_the_beam(input);
    let duration = start.elapsed();
    println!("Part 1 took: {:?}\n", duration);

    println!("Result Part 1: {result}\n");
}

fn part_2(input: &str) {
    let start = Instant::now();
    let result = track_the_beam(input);
    let duration = start.elapsed();
    println!("Part 2 took: {:?}\n", duration);

    println!("Result Part 2: {result}\n");
}

fn main() {
    let input = fs::read_to_string("inputs/day_7/input.txt").unwrap();

    part_1(&input);

    part_2(&input);
}
