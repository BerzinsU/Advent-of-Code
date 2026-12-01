# Advent-of-Code
Puzzles from https://adventofcode.com/

One folder per year.

| Year | Language |
|------|----------|
| [2017](2017) | Clojure (Leiningen) |
| [2019](2019) | Python |
| [2020](2020) | Clojure (Leiningen) |
| [2021](2021) | C++ |
| [2023](2023) | C++ |
| [2025](2025) | Rust |
| [2026](2026) | Rust |

## Rust years

The root `Cargo.toml` is a workspace with one crate per Rust year (`advent_2025`, `advent_2026`, ...). Each year has its own `src/`, `src/bin/day_N.rs` and `inputs/day_N/input.txt`. Inputs are not committed.

```sh
cargo run -p advent_2026 --bin day_1   # one day
cargo run -p advent_2026               # all days of the year
```

New Rust year: copy the layout of the previous one into `YYYY/`, set `name = "advent_YYYY"` in its `Cargo.toml`, and add `"YYYY"` to `members` in the root `Cargo.toml`.
