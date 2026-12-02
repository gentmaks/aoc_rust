#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
    echo "Usage: ./scripts/run.sh <day>" >&2
    exit 2
fi

day_input=$1
if ! [[ $day_input =~ ^([1-9]|1[0-9]|2[0-5])$ ]]; then
    echo "Day must be an integer from 1 through 25: $day_input" >&2
    exit 2
fi

day=$(printf '%02d' "$day_input")
repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
binary="$repo_root/src/bin/$day.rs"
if [[ ! -f $binary ]]; then
    echo "Solution not found: $binary" >&2
    exit 1
fi

cd "$repo_root"
exec cargo run --quiet --bin "$day"
