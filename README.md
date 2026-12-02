# Advent of Code 2026 — Rust

Each day is an independent Cargo binary in `src/bin/` (for example,
`src/bin/01.rs`). Shared code belongs in `src/utils/` and is imported from a
solution via `use aoc_rust::...`.

## Run a solution

```sh
cargo run --bin 01
# or
./scripts/run.sh 1
```

Cargo incrementally compiles the project, so running a solution rebuilds only
what changed. Use `cargo run --release --bin 01` for a benchmarked or
performance-sensitive solution.

## Start a day

```sh
./scripts/new_day.sh 2
```

The script creates `src/bin/02.rs` and `input/02.txt` without overwriting an
existing solution. It can replace the repository's original comment-only day
stubs. Inputs may be named either `01.txt` (preferred) or `1.txt` to support
the original files in this repository.

To copy a puzzle input from the macOS clipboard, use
`./scripts/add_input.sh 2`. Omitting the day uses the next available day.

## Shared utilities

`src/lib.rs` is the project's reusable library. Put general-purpose helpers,
data structures, and algorithms under `src/utils/`, exporting them from
`src/utils/mod.rs`. The built-in `read_input(day)` helper reads a puzzle input
from the `input/` directory.
