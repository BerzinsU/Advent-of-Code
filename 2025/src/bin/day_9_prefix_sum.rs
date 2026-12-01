use std::collections::BTreeSet;
use std::fs;
use std::time::Instant;

type Point = (i64, i64);

fn read_tiles(input: &str) -> Vec<Point> {
    input
        .lines()
        .map(|line| {
            let mut parts = line.split(',');
            (
                parts.next().unwrap().parse().unwrap(),
                parts.next().unwrap().parse().unwrap(),
            )
        })
        .collect()
}

fn calc_area(a: &Point, b: &Point) -> i64 {
    let width = (a.0 - b.0).abs() + 1;
    let length = (a.1 - b.1).abs() + 1;
    width * length
}

fn find_the_largest_area(input: &str) -> i64 {
    let red_tiles = read_tiles(input);
    let n = red_tiles.len();
    let mut largest_area: i64 = 0;

    for i in 0..n {
        for j in (i + 1)..n {
            let area = calc_area(&red_tiles[i], &red_tiles[j]);
            if area > largest_area {
                largest_area = area;
            }
        }
    }
    largest_area
}

// Union-Find data structure for flood fill
struct UnionFind {
    parent: Vec<usize>,
    rank: Vec<usize>,
}

impl UnionFind {
    fn new(size: usize) -> Self {
        Self {
            parent: (0..size).collect(),
            rank: vec![0; size],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]); // Path compression
        }
        self.parent[x]
    }

    fn union(&mut self, x: usize, y: usize) {
        let root_x = self.find(x);
        let root_y = self.find(y);

        if root_x != root_y {
            // Union by rank
            if self.rank[root_x] < self.rank[root_y] {
                self.parent[root_x] = root_y;
            } else if self.rank[root_x] > self.rank[root_y] {
                self.parent[root_y] = root_x;
            } else {
                self.parent[root_y] = root_x;
                self.rank[root_x] += 1;
            }
        }
    }
}

// Step 1: Coordinate compression
fn compress_coordinates(points: &[Point]) -> (Vec<i64>, Vec<i64>) {
    let mut xs = BTreeSet::new();
    let mut ys = BTreeSet::new();

    xs.insert(0);
    ys.insert(0);

    for &(x, y) in points {
        xs.insert(x);
        xs.insert(x + 1);
        ys.insert(y);
        ys.insert(y + 1);
    }

    (xs.into_iter().collect(), ys.into_iter().collect())
}

// Step 2: Draw outline on grid
fn draw_outline(points: &[Point], xs: &[i64], ys: &[i64]) -> Vec<Vec<i64>> {
    let width = xs.len();
    let height = ys.len();
    let mut grid = vec![vec![0; width]; height];

    // Draw edges between consecutive points
    for i in 0..points.len() {
        let p1 = points[i];
        let p2 = points[(i + 1) % points.len()];

        if p1.0 == p2.0 {
            // Vertical edge
            let xi = xs.binary_search(&p1.0).unwrap();
            let yi1 = ys.binary_search(&p1.1).unwrap();
            let yi2 = ys.binary_search(&p2.1).unwrap();

            let yi_min = yi1.min(yi2);
            let yi_max = yi1.max(yi2);
            for row in grid.iter_mut().skip(yi_min).take(yi_max - yi_min + 1) {
                row[xi] = 1;
            }
        } else if p1.1 == p2.1 {
            // Horizontal edge
            let yi = ys.binary_search(&p1.1).unwrap();
            let xi1 = xs.binary_search(&p1.0).unwrap();
            let xi2 = xs.binary_search(&p2.0).unwrap();

            let xi_min = xi1.min(xi2);
            let xi_max = xi1.max(xi2);
            for cell in grid[yi].iter_mut().skip(xi_min).take(xi_max - xi_min + 1) {
                *cell = 1;
            }
        }
    }

    grid
}

// Step 3: Fill interior using Union-Find
fn fill_interior(grid: &mut [Vec<i64>], xs: &[i64], ys: &[i64]) {
    let width = xs.len();
    let height = ys.len();
    let mut uf = UnionFind::new(width * height + 1);
    let outside = width * height;

    // Union adjacent cells with same value
    for yi in 0..height {
        for xi in 0..width {
            let idx = yi * width + xi;
            let val = grid[yi][xi];

            // Check cell above
            if yi > 0 {
                let idx_up = (yi - 1) * width + xi;
                if grid[yi - 1][xi] == val {
                    uf.union(idx, idx_up);
                }
            }

            // Check cell to the left
            if xi > 0 {
                let idx_left = yi * width + (xi - 1);
                if grid[yi][xi - 1] == val {
                    uf.union(idx, idx_left);
                }
            }

            // Connect border cells with value 0 to "outside"
            if val == 0 && (xi == 0 || xi == width - 1 || yi == 0 || yi == height - 1) {
                uf.union(idx, outside);
            }
        }
    }

    // Find the three groups: outside, edge, inside
    let outside_root = uf.find(outside);

    // Find edge root (cells with value 1)
    let edge_root = (0..width * height)
        .find(|&idx| {
            let yi = idx / width;
            let xi = idx % width;
            grid[yi][xi] == 1
        })
        .map(|idx| uf.find(idx))
        .unwrap();

    // Find inside root (not outside, not edge)
    let inside_root = (0..width * height)
        .map(|idx| uf.find(idx))
        .find(|&root| root != outside_root && root != edge_root)
        .unwrap();

    // Fill inside cells with 1
    for (yi, row) in grid.iter_mut().enumerate().take(height) {
        for (xi, cell) in row.iter_mut().enumerate().take(width) {
            let idx = yi * width + xi;
            if uf.find(idx) == inside_root {
                *cell = 1;
            }
        }
    }
}

// Step 4: Build 2D prefix sum
fn build_prefix_sum(grid: &mut [Vec<i64>], xs: &[i64], ys: &[i64]) {
    let width = xs.len();
    let height = ys.len();

    for yi in 0..height {
        for xi in 0..width {
            // Calculate actual cell area (accounting for compressed coordinates)
            let x1 = xs[xi];
            let x2 = if xi + 1 < width { xs[xi + 1] } else { xs[xi] };
            let y1 = ys[yi];
            let y2 = if yi + 1 < height { ys[yi + 1] } else { ys[yi] };

            let cell_area = if grid[yi][xi] > 0 {
                (x2 - x1) * (y2 - y1)
            } else {
                0
            };

            let mut sum = cell_area;

            // Add prefix sums from left and top
            if xi > 0 {
                sum += grid[yi][xi - 1];
            }
            if yi > 0 {
                sum += grid[yi - 1][xi];
            }
            // Subtract double-counted corner
            if xi > 0 && yi > 0 {
                sum -= grid[yi - 1][xi - 1];
            }

            grid[yi][xi] = sum;
        }
    }
}

// Step 5: Query rectangle using prefix sum
fn query_rectangle_area(
    grid: &[Vec<i64>],
    xs: &[i64],
    ys: &[i64],
    x1: i64,
    y1: i64,
    x2: i64,
    y2: i64,
) -> i64 {
    let xi1 = xs.binary_search(&x1).unwrap();
    let yi1 = ys.binary_search(&y1).unwrap();
    let xi2 = xs.binary_search(&x2).unwrap();
    let yi2 = ys.binary_search(&y2).unwrap();

    let mut sum = grid[yi2][xi2];

    if xi1 > 0 {
        sum -= grid[yi2][xi1 - 1];
    }
    if yi1 > 0 {
        sum -= grid[yi1 - 1][xi2];
    }
    if xi1 > 0 && yi1 > 0 {
        sum += grid[yi1 - 1][xi1 - 1];
    }

    sum
}

fn find_the_largest_area_in_constraints(input: &str) -> i64 {
    let red_tiles = read_tiles(input);
    let n = red_tiles.len();

    // Step 1: Compress coordinates
    let (xs, ys) = compress_coordinates(&red_tiles);

    // Step 2: Draw outline
    let mut grid = draw_outline(&red_tiles, &xs, &ys);

    // Step 3: Fill interior
    fill_interior(&mut grid, &xs, &ys);

    // Step 4: Build prefix sum
    build_prefix_sum(&mut grid, &xs, &ys);

    // Step 5: Check all rectangles
    let mut largest_area = 0;

    for i in 0..n {
        for j in (i + 1)..n {
            let (x1, y1) = red_tiles[i];
            let (x2, y2) = red_tiles[j];

            let (x1, x2) = (x1.min(x2), x1.max(x2));
            let (y1, y2) = (y1.min(y2), y1.max(y2));

            let expected_area = calc_area(&red_tiles[i], &red_tiles[j]);
            let actual_area = query_rectangle_area(&grid, &xs, &ys, x1, y1, x2, y2);

            if actual_area == expected_area && expected_area > largest_area {
                largest_area = expected_area;
            }
        }
    }

    largest_area
}

fn part_1(input: &str) {
    let start = Instant::now();
    let result = find_the_largest_area(input);
    let duration = start.elapsed();
    println!("Part 1 took: {:?}\n", duration);
    println!("Result Part 1: {result}\n");
}

fn part_2(input: &str) {
    let start = Instant::now();
    let result = find_the_largest_area_in_constraints(input);
    let duration = start.elapsed();
    println!("Part 2 took: {:?}\n", duration);
    println!("Result Part 2: {result}\n");
}

fn main() {
    let input = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/inputs/day_9/input.txt"
    ))
    .unwrap();

    part_1(&input);
    part_2(&input);
}
