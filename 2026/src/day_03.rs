use std::fs;

struct Forest {
    grid: Vec<char>,
    width: i64,
    length: i64,
    trees: Vec<[i64; 2]>,
}

impl Forest {
    fn new(input: &str) -> Self {
        let lines: Vec<&str> = input.lines().collect();
        let length = lines.len() as i64;
        let width = lines[0].len() as i64;
        let mut grid: Vec<char> = Vec::new();
        let mut trees: Vec<[i64; 2]> = Vec::new();
        for (y, line) in lines.iter().enumerate() {
            for (x, item) in line.chars().enumerate() {
                grid.push(item);
                if item == '#' {
                    trees.push([y as i64, x as i64]);
                }
            }
        }

        Forest {
            grid,
            width,
            length,
            trees,
        }
    }
    fn get(&self, row: i64, col: i64) -> Option<char> {
        if (0..self.length).contains(&row) && (0..self.width).contains(&col) {
            Some(self.grid[(row * self.width + col) as usize])
        } else {
            None
        }
    }
    fn is_tree(&self, row: i64, col: i64) -> bool {
        self.get(row, col) == Some('#')
    }
}

fn part_1(input: &str) -> i64 {
    let mut res: i64 = 0;
    let forest = Forest::new(input);

    for (k, &[row, col]) in forest.trees.iter().enumerate() {
        for &[row2, col2] in &forest.trees[k + 1..] {
            if row != row2 {
                break;
            }
            let offset = col2 - col;

            if forest.is_tree(row + offset, col) && forest.is_tree(row + offset, col + offset) {
                res += 1;
            }
        }
    }
    res
}

fn part_2(input: &str) -> i64 {
    let mut res: i64 = 0;
    let forest = Forest::new(input);

    for (k, &[row, col]) in forest.trees.iter().enumerate() {
        for &[row2, col2] in &forest.trees[k + 1..] {
            let offset_i = row2 - row;
            let offset_j = col2 - col;
            if offset_j < 0 || offset_i < 1 {
                continue;
            }
            if forest.is_tree(row - offset_j, col + offset_i)
                && forest.is_tree(row + offset_i - offset_j, col + offset_i + offset_j)
            {
                res += 1;
            }
        }
    }
    res
}

pub fn run() {
    use std::time::Instant;

    let input = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/inputs/day_3/input.txt"
    ))
    .unwrap();

    let start = Instant::now();
    let result = part_1(&input);
    println!("Day 3 Part 1: {} ({:?})", result, start.elapsed());

    let start = Instant::now();
    let result = part_2(&input);
    println!("Day 3 Part 2: {} ({:?})", result, start.elapsed());
}
