use std::{fs, str::from_utf8};

fn part_1(input: &str) -> i64 {
    let mut invalid_ids = 0;
    let ids: Vec<&str> = input.split_terminator(',').collect();

    for id in ids {
        let id_range: Vec<&str> = id.split_terminator('-').collect();
        let from: i64 = id_range[0].parse().unwrap();
        let to: i64 = id_range[1].parse().unwrap();

        for id in from..=to {
            let id_str = id.to_string();
            //check only even sized ids for symmetry
            if id_str.len() % 2 == 0 {
                let (first, last) = id_str.split_at(id_str.len() / 2);
                if first == last {
                    invalid_ids += id;
                }
            }
        }
    }

    invalid_ids
}

fn part_2(input: &str) -> i64 {
    let mut invalid_ids = 0;
    let ids: Vec<&str> = input.split_terminator(',').collect();

    for id in ids {
        let id_range: Vec<&str> = id.split_terminator('-').collect();
        let from: i64 = id_range[0].parse().unwrap();
        let to: i64 = id_range[1].parse().unwrap();

        for id in from..=to {
            let id_str = id.to_string();
            //check only even sized chunks
            for chunk_size in 1..=id_str.len() / 2 {
                if id_str.len() % chunk_size == 0 {
                    let chunks: Vec<&str> = id_str
                        .as_bytes()
                        .chunks(chunk_size)
                        .map(|chunk| from_utf8(chunk).unwrap())
                        .collect();

                    if chunks
                        .first()
                        .is_none_or(|first| chunks.iter().all(|s| s == first))
                    {
                        invalid_ids += id;
                        break;
                    }
                }
            }
        }
    }

    invalid_ids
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
