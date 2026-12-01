use std::{collections::HashMap, fs};

enum Dir {
    Asc,
    Desc,
}

fn get_contraptions(input: &str, dir: Dir) -> i64 {
    let mut m: HashMap<i64, i64> = HashMap::new();
    for line in input.lines() {
        let id: i64 = line.parse().unwrap();
        *m.entry(id).or_insert(0) += 1;
    }
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by_key(|&(_, count)| match dir {
        Dir::Asc => count,
        Dir::Desc => -count,
    });
    v[..3].iter().map(|&(id, _)| id).product()
}

pub fn run() {
    use std::time::Instant;

    let input = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/inputs/day_1/input.txt"
    ))
    .unwrap();

    let start = Instant::now();
    let result = get_contraptions(&input, Dir::Desc);
    println!("Day 1 Part 1: {} ({:?})", result, start.elapsed());

    let start = Instant::now();
    let result = get_contraptions(&input, Dir::Asc);
    println!("Day 1 Part 2: {} ({:?})", result, start.elapsed());
}
