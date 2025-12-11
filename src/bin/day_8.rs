use std::collections::HashSet;
use std::fs;
use std::time::Instant;

fn distance_squared(a: (i64, i64, i64), b: (i64, i64, i64)) -> i64 {
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    let dz = a.2 - b.2;
    dx * dx + dy * dy + dz * dz
}

fn connect_the_boxes(input: &str) -> i64 {
    let boxes: Vec<(i64, i64, i64)> = input
        .lines()
        .map(|line| {
            let mut parts = line.split(',');
            (
                parts.next().unwrap().parse().unwrap(),
                parts.next().unwrap().parse().unwrap(),
                parts.next().unwrap().parse().unwrap(),
            )
        })
        .collect();

    let n: usize = boxes.len();
    let k: usize = if n > 20 { 1000 } else { 10 };
    let mut all_edges: Vec<(i64, usize, usize)> = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            all_edges.push((distance_squared(boxes[i], boxes[j]), i, j));
        }
    }
    all_edges.sort_unstable_by_key(|edge| edge.0);
    let shortest = &all_edges[..k.min(all_edges.len())];

    let mut circuits: Vec<HashSet<usize>> = vec![HashSet::from([shortest[0].1, shortest[0].2])];

    for &(_dist, i, j) in shortest.iter().skip(1) {
        let found_indices: Vec<usize> = circuits
            .iter()
            .enumerate()
            .filter(|(_, set)| set.contains(&i) || set.contains(&j))
            .map(|(idx, _)| idx)
            .collect();

        if found_indices.is_empty() {
            circuits.push(HashSet::from([i, j]));
        } else if found_indices.len() == 1 {
            circuits[found_indices[0]].insert(i);
            circuits[found_indices[0]].insert(j);
        } else {
            let first_index = found_indices[0];
            for &idx in &found_indices[1..] {
                let to_merge = circuits[idx].clone();
                circuits[first_index].extend(to_merge);
            }

            circuits[first_index].insert(i);
            circuits[first_index].insert(j);
            for &idx in found_indices[1..].iter().rev() {
                circuits.remove(idx);
            }
        }
    }

    circuits.sort_by_key(|set| std::cmp::Reverse(set.len()));
    circuits[..3].iter().map(|set| set.len() as i64).product()
}

fn connect_all_the_boxes(input: &str) -> i64 {
    let boxes: Vec<(i64, i64, i64)> = input
        .lines()
        .map(|line| {
            let mut parts = line.split(',');
            (
                parts.next().unwrap().parse().unwrap(),
                parts.next().unwrap().parse().unwrap(),
                parts.next().unwrap().parse().unwrap(),
            )
        })
        .collect();

    let n: usize = boxes.len();
    let mut all_edges: Vec<(i64, usize, usize)> = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            all_edges.push((distance_squared(boxes[i], boxes[j]), i, j));
        }
    }
    all_edges.sort_unstable_by_key(|edge| edge.0);

    let mut circuits: Vec<HashSet<usize>> = vec![HashSet::from([all_edges[0].1, all_edges[0].2])];

    let mut idx = 0;
    loop {
        let i = all_edges[idx].1;
        let j = all_edges[idx].2;

        let found_indices: Vec<usize> = circuits
            .iter()
            .enumerate()
            .filter(|(_, set)| set.contains(&i) || set.contains(&j))
            .map(|(idx, _)| idx)
            .collect();

        if found_indices.is_empty() {
            circuits.push(HashSet::from([i, j]));
        } else if found_indices.len() == 1 {
            circuits[found_indices[0]].insert(i);
            circuits[found_indices[0]].insert(j);
        } else {
            let first_index = found_indices[0];
            for &idx in &found_indices[1..] {
                let to_merge = circuits[idx].clone();
                circuits[first_index].extend(to_merge);
            }

            circuits[first_index].insert(i);
            circuits[first_index].insert(j);
            for &idx in found_indices[1..].iter().rev() {
                circuits.remove(idx);
            }
        }
        if circuits.len() == 1 && circuits[0].len() == n {
            return boxes[i].0 * boxes[j].0;
        }
        idx += 1;
    }
}

fn part_1(input: &str) {
    let start = Instant::now();
    let result = connect_the_boxes(input);
    let duration = start.elapsed();
    println!("Part 1 took: {:?}\n", duration);

    println!("Result Part 1: {result}\n");
}

fn part_2(input: &str) {
    let start = Instant::now();
    let result = connect_all_the_boxes(input);
    let duration = start.elapsed();
    println!("Part 2 took: {:?}\n", duration);
    println!("Result Part 2: {result}\n");
}

fn main() {
    let input = fs::read_to_string("inputs/day_8/input.txt").unwrap();

    part_1(&input);

    part_2(&input);
}
