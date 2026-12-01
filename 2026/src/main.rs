use advent_2026::*;
use std::time::Instant;

fn main() {
    println!("=== Advent of Code 2026 ===\n");

    let start = Instant::now();

    day_01::run();

    let duration = start.elapsed();
    println!("\n=== Total runtime: {:?} ===", duration);
}
