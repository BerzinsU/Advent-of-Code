use std::fs;
use std::time::Instant;

const DIRECTIONS: [(i32, i32); 8] = [
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
];

const ROLL_CHAR: char = '@';
const EMPTY_CHAR: char = '.';

struct Grid {
    data: Vec<char>,
    width: usize,
    height: usize,
}

impl Grid {
    fn new(input: &str) -> Self {
        let lines: Vec<&str> = input.lines().collect();
        let height = lines.len();
        let width = lines[0].len();
        let data = lines.iter().flat_map(|line| line.chars()).collect();
        Grid {
            data,
            width,
            height,
        }
    }
    fn get(&self, row: usize, col: usize) -> Option<&char> {
        if row < self.height && col < self.width {
            Some(&self.data[row * self.width + col])
        } else {
            None
        }
    }
    fn get_neighbours(&self, row: usize, col: usize) -> Vec<&char> {
        let mut neighbours: Vec<&char> = vec![];
        for (dr, dc) in DIRECTIONS {
            let new_row = row as i32 + dr;
            let new_col = col as i32 + dc;

            if new_row >= 0
                && new_row < self.height as i32
                && new_col >= 0
                && new_col < self.width as i32
            {
                neighbours.push(self.get(new_row as usize, new_col as usize).unwrap());
            }
        }
        neighbours
    }
    fn replace_at(&mut self, coordinates: &[usize], element: char) {
        for &coord in coordinates {
            self.data[coord] = element;
        }
    }
}

fn get_accessible_rolls(grid: &Grid) -> Vec<usize> {
    let mut roll_coordinates: Vec<usize> = vec![];
    for (idx, &cell) in grid.data.iter().enumerate() {
        let row = idx / grid.width;
        let col = idx % grid.width;

        if cell == ROLL_CHAR {
            let neighbouring_rolls_count = grid
                .get_neighbours(row, col)
                .into_iter()
                .filter(|c| **c == ROLL_CHAR)
                .count();
            if neighbouring_rolls_count < 4 {
                roll_coordinates.push(idx);
            }
        }
    }
    roll_coordinates
}

fn part_1(input: &str) {
    let grid: Grid = Grid::new(input);

    let accessible_rolls = get_accessible_rolls(&grid).len();

    println!("Result Part 1: {accessible_rolls}");
}

fn part_2(input: &str) {
    let mut accessible_rolls = 0;
    let mut grid: Grid = Grid::new(input);

    loop {
        let roll_coordinates = get_accessible_rolls(&grid);
        accessible_rolls += roll_coordinates.len();
        if !roll_coordinates.is_empty() {
            grid.replace_at(&roll_coordinates, EMPTY_CHAR);
        } else {
            break;
        }
    }

    println!("Result Part 2: {accessible_rolls}");
}

fn main() {
    let input = fs::read_to_string("inputs/day_4/input.txt").unwrap();

    let start = Instant::now();
    part_1(&input);
    let duration = start.elapsed();
    println!("Part 1 took: {:?}\n", duration);

    let start = Instant::now();
    part_2(&input);
    let duration = start.elapsed();
    println!("Part 2 took: {:?}", duration);
}
