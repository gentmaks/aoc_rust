#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
    echo "Usage: ./scripts/new_day.sh <day>" >&2
    exit 2
fi

day_input=$1
if ! [[ $day_input =~ ^([1-9]|1[0-9]|2[0-5])$ ]]; then
    echo "Day must be an integer from 1 through 25: $day_input" >&2
    exit 2
fi

day=$(printf '%02d' "$day_input")
repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
solution="$repo_root/src/bin/$day.rs"
input="$repo_root/input/$day.txt"

if [[ -e $solution ]]; then
    placeholder="// Day $day_input of advent of code in rust"
    if [[ $(<"$solution") != "$placeholder" ]]; then
        echo "Refusing to overwrite existing solution: $solution" >&2
        exit 1
    fi
fi

mkdir -p "$repo_root/src/bin" "$repo_root/input"
cat > "$solution" <<EOF
use aoc_rust::read_input;

const DAY: u8 = $day_input;

fn main() {
    let input = read_input(DAY);

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(_input: &str) -> String {
    todo!()
}

fn part2(_input: &str) -> String {
    todo!()
}
EOF

touch "$input"
printf 'Created %s and %s\n' "${solution#$repo_root/}" "${input#$repo_root/}"
