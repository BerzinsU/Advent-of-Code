use std::fs;
use std::time::Instant;

struct Inventory {
    ranges: Vec<(i64, i64)>,
    ingredients: Vec<i64>,
}

impl Inventory {
    fn new(input: &str) -> Self {
        let (ranges_str, ingredients_str) = input.split_once("\n\n").unwrap();

        let mut ranges: Vec<(i64, i64)> = ranges_str
            .lines()
            .map(|line| {
                let (from, to) = line.split_once('-').unwrap();
                (from.parse().unwrap(), to.parse().unwrap())
            })
            .collect();

        ranges.sort_unstable_by_key(|r| r.0);

        let ingredients: Vec<i64> = ingredients_str
            .lines()
            .map(|line| line.parse().unwrap())
            .collect();

        Inventory {
            ranges,
            ingredients,
        }
    }

    fn contains_ingredient(&self, ingredient: i64) -> bool {
        self.ranges
            .binary_search_by(|(start, end)| {
                if ingredient < *start {
                    std::cmp::Ordering::Greater
                } else if ingredient > *end {
                    std::cmp::Ordering::Less
                } else {
                    std::cmp::Ordering::Equal
                }
            })
            .is_ok()
    }

    fn count_fresh_on_hand(&self) -> i64 {
        self.ingredients
            .iter()
            .filter(|&&ingredient| self.contains_ingredient(ingredient))
            .count() as i64
    }

    fn merge_ranges(&mut self) {
        let mut merged: Vec<(i64, i64)> = Vec::new();

        for &(start, end) in &self.ranges {
            if let Some(last) = merged.last_mut() {
                if start <= last.1 + 1 {
                    last.1 = last.1.max(end);
                } else {
                    merged.push((start, end));
                }
            } else {
                merged.push((start, end));
            }
        }

        self.ranges = merged;
    }

    fn count_possible_fresh(&self) -> i64 {
        self.ranges.iter().map(|(start, end)| 1 + end - start).sum()
    }
}

fn part_1(input: &str) {
    let start = Instant::now();
    let inventory = Inventory::new(input);
    let duration = start.elapsed();
    println!("Setup took: {:?}", duration);
    let start = Instant::now();
    let fresh_ingredients = inventory.count_fresh_on_hand();
    let duration = start.elapsed();
    println!("Part 1 took: {:?}\n", duration);

    println!("Result Part 1: {fresh_ingredients}\n");
}

fn part_2(input: &str) {
    let start = Instant::now();
    let mut inventory = Inventory::new(input);
    let duration = start.elapsed();
    println!("Setup took: {:?}", duration);

    let start = Instant::now();

    inventory.merge_ranges();

    let fresh_ingredients = inventory.count_possible_fresh();

    let duration = start.elapsed();
    println!("Part 2 took: {:?}\n", duration);
    println!("Result Part 2: {fresh_ingredients}");
}

fn main() {
    let input = fs::read_to_string("inputs/day_5/input.txt").unwrap();

    part_1(&input);

    part_2(&input);
}
