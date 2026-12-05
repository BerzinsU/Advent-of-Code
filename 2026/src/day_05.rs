use std::{collections::VecDeque, fs, num::ParseIntError, str::FromStr};

#[derive(Clone, Copy)]
enum Button {
    Digit(i64),
    Mul(i64),
    Div(i64),
    Replace(i64, i64),
    Oct,
    Bksp,
}

impl FromStr for Button {
    type Err = ParseIntError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s.trim_matches(['[', ']']) {
            "oct" => Button::Oct,
            "bksp" => Button::Bksp,
            s if let Some(n) = s.strip_prefix('*') => Button::Mul(n.parse()?),
            s if let Some(n) = s.strip_prefix('/') => Button::Div(n.parse()?),
            s if let Some((f, t)) = s.split_once("->") => Button::Replace(f.parse()?, t.parse()?),
            s => Button::Digit(s.parse()?),
        })
    }
}

fn to_oct(mut n: i64) -> i64 {
    let (mut r, mut p) = (0, 1);
    while n > 0 {
        r += n % 8 * p;
        p *= 10;
        n /= 8;
    }
    r
}

fn replace_digit(mut n: i64, from: i64, to: i64) -> i64 {
    let (mut r, mut p) = (0, 1);
    loop {
        let d = n % 10;
        r += if d == from { to } else { d } * p;
        p *= 10;
        n /= 10;
        if n == 0 {
            break r;
        }
    }
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|b| b.parse().unwrap())
        .collect()
}

fn apply_button(n: i64, b: Button) -> i64 {
    match b {
        Button::Digit(d) => n * 10 + d,
        Button::Mul(k) => n * k,
        Button::Div(k) => n / k,
        Button::Bksp => n / 10,
        Button::Oct => to_oct(n),
        Button::Replace(f, t) => replace_digit(n, f, t),
    }
}

fn solve(buttons: &[Button], max_presses: Option<u32>) -> i64 {
    const LIMIT: i64 = 10000;

    let mut seen = vec![false; LIMIT as usize];
    seen[0] = true;
    let mut todo = VecDeque::from([(0, 0)]);
    let mut sum = 0;
    while let Some((n, presses)) = todo.pop_front() {
        sum += n;
        if max_presses.is_some_and(|max| presses >= max) {
            continue;
        }
        for &b in buttons {
            let m = apply_button(n, b);
            if m < LIMIT && !seen[m as usize] {
                seen[m as usize] = true;
                todo.push_back((m, presses + 1));
            }
        }
    }
    sum
}

fn part_1(input: &str) -> i64 {
    let buttons = parse_buttons(input);

    solve(&buttons, Some(3))
}

fn part_2(input: &str) -> i64 {
    let buttons = parse_buttons(input);

    solve(&buttons, None)
}

pub fn run() {
    use std::time::Instant;

    let input = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/inputs/day_5/input.txt"
    ))
    .unwrap();

    let start = Instant::now();
    let result = part_1(&input);
    println!("Day 5 Part 1: {} ({:?})", result, start.elapsed());

    let start = Instant::now();
    let result = part_2(&input);
    println!("Day 5 Part 2: {} ({:?})", result, start.elapsed());
}
