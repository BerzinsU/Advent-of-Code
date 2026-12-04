use std::fs;

fn fits_period(line: &[u8], p: usize, buf: &mut Vec<u8>) -> bool {
    let mut chunks = line.chunks(p);
    buf.clear();
    buf.extend_from_slice(chunks.next().unwrap());
    for chunk in chunks {
        for (x, &y) in buf.iter_mut().zip(chunk) {
            match (*x, y) {
                (b'?', c) => *x = c,
                (_, b'?') => {}
                (a, b) if a != b => return false,
                _ => {}
            }
        }
    }
    true
}

fn shortest_period(line: &str) -> usize {
    let bytes = line.as_bytes();
    let mut buf = Vec::with_capacity(bytes.len());
    (1..=bytes.len())
        .find(|&p| fits_period(bytes, p, &mut buf))
        .unwrap_or(0)
}

fn part_1(input: &str) -> usize {
    input.lines().map(shortest_period).sum()
}

fn part_2(input: &str) -> usize {
    shortest_period(&input.lines().collect::<String>())
}

pub fn run() {
    use std::time::Instant;

    let input = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/inputs/day_4/input.txt"
    ))
    .unwrap();

    let start = Instant::now();
    let result = part_1(&input);
    println!("Day 4 Part 1: {} ({:?})", result, start.elapsed());

    let start = Instant::now();
    let result = part_2(&input);
    println!("Day 4 Part 2: {} ({:?})", result, start.elapsed());
}
