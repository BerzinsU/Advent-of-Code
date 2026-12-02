use std::fs;

fn idx(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unknown index {c}"),
    }
}

const MAP: [[i64; 6]; 6] = [
    [6, 1, 2, 3, 4, 5],
    [5, 6, 1, 2, 3, 4],
    [4, 5, 6, 1, 2, 3],
    [3, 4, 5, 6, 1, 2],
    [2, 3, 4, 5, 6, 1],
    [1, 2, 3, 4, 5, 6],
];

fn part_1(program: &str) -> i64 {
    let mut res: i64 = 0;
    for line in program.lines() {
        let mut pos = 0;
        res = 0;
        for c in line.chars() {
            res += MAP[pos][idx(c)];
            pos = idx(c);
        }
        // println!("{res}");
    }
    res
}

fn part_2(program: &str) -> i64 {
    let mut res: i64 = 0;
    for line in program.lines() {
        res = 0;
        let mut counts = [0i64; 6];
        for c in line.chars() {
            counts[idx(c)] += 1;
        }

        let mut pos = 0;
        for c in "rvbgyo".chars() {
            let c_idx = idx(c);
            let dist = MAP[pos][c_idx];
            if counts[c_idx] > 0 {
                res += dist + (MAP[c_idx][c_idx] * (counts[c_idx] - 1));
                pos = idx(c);
            }
        }
        // println!("{res}");
    }
    res
}

pub fn run() {
    use std::time::Instant;

    let input = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/inputs/day_2/input.txt"
    ))
    .unwrap();

    let start = Instant::now();
    let result = part_1(&input);
    println!("Day 2 Part 1: {} ({:?})", result, start.elapsed());

    let start = Instant::now();
    let result = part_2(&input);
    println!("Day 2 Part 2: {} ({:?})", result, start.elapsed());
}
