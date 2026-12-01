use std::fs;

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

pub fn run() {
    use std::time::Instant;

    let input = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/inputs/day_5/input.txt"
    ))
    .unwrap();

    let start = Instant::now();
    let inventory = Inventory::new(&input);
    let result = inventory.count_fresh_on_hand();
    println!("Day 5 Part 1: {} ({:?})", result, start.elapsed());

    let start = Instant::now();
    let mut inventory = Inventory::new(&input);
    inventory.merge_ranges();
    let result = inventory.count_possible_fresh();
    println!("Day 5 Part 2: {} ({:?})", result, start.elapsed());
}
