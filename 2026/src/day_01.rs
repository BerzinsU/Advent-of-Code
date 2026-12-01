use std::fs;

fn part_1(_input: &str) -> i64 {
    todo!()
}

fn part_2(_input: &str) -> i64 {
    todo!()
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
