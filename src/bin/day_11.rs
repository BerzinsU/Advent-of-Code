use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::time::Instant;

fn read_nodes(input: &str) -> HashMap<String, Vec<String>> {
    input
        .lines()
        .map(|line| {
            let (key, values) = line.split_once(':').unwrap();
            let vec = values
                .split_whitespace()
                .map(|part| part.to_string())
                .collect();
            (key.to_string(), vec)
        })
        .collect()
}

const START_NODE: &str = "you";
const RACK_START_NODE: &str = "svr";
const END_NODE: &str = "out";

fn count_paths(
    current: &str,
    target: &str,
    path: &mut HashSet<String>,
    graph: &HashMap<String, Vec<String>>,
    must_visit: Option<&Vec<&str>>,
    cache: &mut HashMap<(String, BTreeSet<String>), i64>,
    collected: &mut BTreeSet<String>,
) -> i64 {
    if path.contains(&current.to_string()) {
        return 0;
    }

    let cache_key = (current.to_string(), collected.clone());

    if let Some(&cached_result) = cache.get(&cache_key) {
        return cached_result;
    }

    path.insert(current.to_string());
    if let Some(required) = must_visit
        && required.contains(&current)
    {
        collected.insert(current.to_string());
    }

    if current == target {
        let result = if let Some(nodes) = must_visit {
            let all_visited = nodes.iter().all(|node| path.contains(&node.to_string()));
            if all_visited { 1 } else { 0 }
        } else {
            1
        };
        path.remove(current);
        collected.remove(current);
        cache.insert(cache_key, result);
        return result;
    }

    let mut total = 0;
    if let Some(neighbours) = graph.get(current) {
        for neighbour in neighbours {
            total += count_paths(neighbour, target, path, graph, must_visit, cache, collected);
        }
    }
    path.remove(current);
    collected.remove(current);

    cache.insert(cache_key, total);
    total
}

fn find_all_paths_from_you(input: &str) -> i64 {
    let nodes = read_nodes(input);
    let mut cache = HashMap::new();
    count_paths(
        START_NODE,
        END_NODE,
        &mut HashSet::new(),
        &nodes,
        None,
        &mut cache,
        &mut BTreeSet::new(),
    )
}

fn find_all_paths_from_rack(input: &str) -> i64 {
    let nodes = read_nodes(input);
    let must_visit: Vec<&str> = vec!["dac", "fft"];
    let mut cache = HashMap::new();
    count_paths(
        RACK_START_NODE,
        END_NODE,
        &mut HashSet::new(),
        &nodes,
        Some(&must_visit),
        &mut cache,
        &mut BTreeSet::new(),
    )
}

fn part_1(input: &str) {
    let start = Instant::now();
    let result = find_all_paths_from_you(input);
    let duration = start.elapsed();
    println!("Part 1 took: {:?}\n", duration);

    println!("Result Part 1: {result}\n");
}

fn part_2(input: &str) {
    let start = Instant::now();
    let result = find_all_paths_from_rack(input);
    let duration = start.elapsed();
    println!("Part 2 took: {:?}\n", duration);
    println!("Result Part 2: {result}\n");
}

fn main() {
    let input = fs::read_to_string("inputs/day_11/input.txt").unwrap();

    part_1(&input);

    // let input2 = fs::read_to_string("inputs/day_11/test_2.txt").unwrap();
    part_2(&input);
}
