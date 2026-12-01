use advent_2025::*;
use std::time::Instant;

fn main() {
    println!("=== Advent of Code 2025 ===\n");

    let start = Instant::now();

    day_01::run();
    day_02::run();
    day_03::run();
    day_04::run();
    day_05::run();
    day_06::run();
    day_07::run();
    day_08::run();
    day_09::run();
    day_10::run();
    day_11::run();
    day_12::run();

    let duration = start.elapsed();
    println!("\n=== Total runtime: {:?} ===", duration);
}
