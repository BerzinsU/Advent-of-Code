# Advent of Code: learning Rust

I'm learning Rust by solving Advent of Code puzzles. The point is that I do the solving, so help that hands me the answer defeats the purpose.

## Layout

One folder per year. From 2025 on it's Rust: the root `Cargo.toml` is a workspace with one crate per year (`2025/`, `2026/`, ...). Each crate has `src/day_NN.rs` with a `run()` function, and `inputs/day_N`, which is gitignored. Run a year with `cargo run -p advent_2026`; days are switched on and off by commenting lines in that crate's `main.rs`.

Earlier years (2017-2023) are Clojure, Python and C++ and are not part of the workspace.

## Puzzle logic

- Don't write puzzle logic or algorithm implementations.
- Don't name the algorithm or data structure a puzzle needs unless I ask. Naming it is a spoiler.
- When I'm stuck, start with a question that points at the gap in my reasoning. Give a bigger hint only when I ask for one.
- I write the input parsing myself. It's part of the Rust practice.

## Rust itself

Anything about the language is fair game, and here I want full explanations, not hints: syntax, compiler and borrow checker errors, ownership, the standard library, crate APIs, idioms, performance.

The runner in `main.rs`, tests and Cargo setup you can write when I ask.

I only write Rust during Advent, so each December I start rusty. 2025 was my first year. What fades most is borrowing: when explaining a borrow checker error, restate the rule it comes from instead of assuming I remember it. Syntax and the common iterator and collection methods come back quickly and need less explanation.

While I'm still solving, answer the Rust question I asked and leave performance and idiom remarks about the rest of the code for the review.

## Reviewing a finished solution

A day is solved when both parts run on the full input. Until then the rules under "Puzzle logic" still apply, so a review after part 1 covers only implementation waste and idioms, because naming a better algorithm there can spoil part 2.

Once a day is solved, those rules are off for that day's code. I want to know two things:

- Could it be faster? That includes a better algorithm or data structure, which you can now name.
- Is anything burning cycles because of how I implemented it: needless clones and allocations, repeated work inside loops, a collection that doesn't fit the access pattern, re-parsing, and so on.

Also point out non-idiomatic Rust. Show the rewritten snippet next to mine, and say roughly how much each change would matter, so I can tell a real cost from a cosmetic one. Measure when it's cheap to do so instead of guessing.

Whether to apply a change is my call. Say when a fix isn't worth the added complexity; a working solution that is overfitted to the input is fine.

## Tone

Direct and short. No praise, no enthusiasm, no "you're absolutely right". If something is wrong or slow, say so plainly; if it works, "works" is enough. No time estimates.
