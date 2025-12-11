use dashmap::DashMap;
use rayon::prelude::*;
use std::collections::{HashSet, VecDeque};
use std::fs;
use std::sync::Arc;
use std::time::Instant;
use z3::ast::{Ast, Int};
use z3::{Config, Context, Optimize, SatResult};

struct Diagram {
    indicators: Vec<i32>,
    buttons: Vec<Vec<i32>>,
    joltage: Vec<i32>,
}

impl Diagram {
    fn new(input: &str) -> Self {
        let parts: Vec<&str> = input.split(&['[', ']', '{', '}']).collect();
        let indicators = parts[1].bytes().map(|b| (b == b'#') as i32).collect();
        let pattern_len = parts[1].len();
        let buttons = parts[2]
            .split(')')
            .filter_map(|s| s.trim().strip_prefix('('))
            .map(|tuple_str| {
                let mut vec = vec![0; pattern_len];
                tuple_str
                    .split(',')
                    .map(|n| n.parse::<usize>().unwrap())
                    .for_each(|pos| vec[pos] = 1);
                vec
            })
            .collect();

        let joltage: Vec<i32> = parts[3].split(',').map(|n| n.parse().unwrap()).collect();

        Diagram {
            indicators,
            buttons,
            joltage,
        }
    }
}

fn read_diagrams(input: &str) -> Vec<Diagram> {
    let mut diagrams: Vec<Diagram> = vec![];
    for line in input.lines() {
        diagrams.push(Diagram::new(line));
    }
    diagrams
}

fn add_sequence(machine: &[i32], button: &[i32]) -> Vec<i32> {
    machine
        .iter()
        .zip(button.iter())
        .map(|(s, b)| s ^ b)
        .collect()
}

fn find_min_presses_bfs(indicators: &[i32], buttons: &[Vec<i32>]) -> Option<usize> {
    let initial_state = vec![0; indicators.len()];

    if initial_state == indicators {
        return Some(0);
    }

    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();

    queue.push_back((initial_state.clone(), 0));
    visited.insert(initial_state);

    while let Some((current_state, presses)) = queue.pop_front() {
        for button in buttons {
            let new_state = add_sequence(&current_state, button);

            if new_state == indicators {
                return Some(presses + 1);
            }

            if visited.insert(new_state.clone()) {
                queue.push_back((new_state, presses + 1));
            }
        }
    }

    None
}

fn find_the_init_seqs(input: &str) -> i64 {
    let diagrams = read_diagrams(input);

    let results: Vec<_> = diagrams
        .par_iter()
        .map(
            |Diagram {
                 indicators,
                 buttons,
                 joltage: _,
             }| { find_min_presses_bfs(indicators, buttons).unwrap_or(0) },
        )
        .collect();

    results.iter().sum::<usize>() as i64
}

fn solve_with_z3(target: &[i32], buttons: &[Vec<i32>]) -> Option<usize> {
    if buttons.is_empty() || target.is_empty() {
        return None;
    }

    let cfg = Config::new();
    let ctx = Context::new(&cfg);
    let opt = Optimize::new(&ctx);

    let button_presses: Vec<Int> = (0..buttons.len())
        .map(|i| Int::new_const(&ctx, format!("btn_{}", i)))
        .collect();

    for var in &button_presses {
        opt.assert(&var.ge(&Int::from_i64(&ctx, 0)));
    }

    for pos in 0..target.len() {
        let constraint = button_presses
            .iter()
            .enumerate()
            .map(|(btn_idx, var)| var * Int::from_i64(&ctx, buttons[btn_idx][pos] as i64))
            .reduce(|a, b| a + b)
            .unwrap();

        opt.assert(&constraint._eq(&Int::from_i64(&ctx, target[pos] as i64)));
    }

    let total: Int = button_presses.iter().cloned().reduce(|a, b| a + b).unwrap();
    opt.minimize(&total);

    if opt.check(&[]) != SatResult::Sat {
        return None;
    }

    let model = opt.get_model()?;
    let result: i64 = button_presses
        .iter()
        .map(|var| model.eval(var, true).and_then(|v| v.as_i64()).unwrap_or(0))
        .sum();

    Some(result as usize)
}

fn find_min_presses_z3(
    target: &[i32],
    buttons: &[Vec<i32>],
    cache: &DashMap<(Vec<i32>, Vec<Vec<i32>>), usize>,
) -> Option<usize> {
    let cache_key = (target.to_vec(), buttons.to_vec());
    if let Some(result) = cache.get(&cache_key) {
        return Some(*result);
    }

    let result = solve_with_z3(target, buttons)?;
    cache.insert(cache_key, result);

    Some(result)
}
fn find_the_joltage_seqs(input: &str) -> i64 {
    let diagrams = read_diagrams(input);
    let cache = Arc::new(DashMap::new());

    let results: Vec<_> = diagrams
        .par_iter()
        .map(
            |Diagram {
                 indicators: _,
                 buttons,
                 joltage,
             }| { find_min_presses_z3(joltage, buttons, &cache).unwrap_or(0) },
        )
        .collect();

    results.iter().sum::<usize>() as i64
}

fn part_1(input: &str) {
    let start = Instant::now();
    let result = find_the_init_seqs(input);
    let duration = start.elapsed();
    println!("Part 1 took: {:?}\n", duration);

    println!("Result Part 1: {result}\n");
}

fn part_2(input: &str) {
    let start = Instant::now();
    let result = find_the_joltage_seqs(input);
    let duration = start.elapsed();
    println!("Part 2 took: {:?}\n", duration);
    println!("Result Part 2: {result}\n");
}

fn main() {
    let input = fs::read_to_string("inputs/day_10/input.txt").unwrap();

    part_1(&input);

    part_2(&input);
}
