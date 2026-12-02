#!/usr/bin/env bash
set -euo pipefail

if [[ $# -gt 1 ]]; then
    echo "Usage: ./scripts/add_input.sh [day]" >&2
    exit 2
fi

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
input_dir="$repo_root/input"
mkdir -p "$input_dir"

if [[ $# -eq 1 ]]; then
    day_input=$1
else
    max=0
    for file in "$input_dir"/*.txt; do
        [[ -f "$file" ]] || continue

        name="${file##*/}"
        if [[ "$name" =~ ^([0-9]+)\.txt$ ]]; then
            number=$((10#${BASH_REMATCH[1]}))
            if (( number > max )); then
                max=$number
            fi
        fi
    done
    day_input=$((max + 1))
fi

if ! [[ $day_input =~ ^([1-9]|1[0-9]|2[0-5])$ ]]; then
    echo "Day must be an integer from 1 through 25: $day_input" >&2
    exit 2
fi

day=$(printf '%02d' "$day_input")
target="$input_dir/$day.txt"
if [[ -e $target || -e "$input_dir/$day_input.txt" ]]; then
    echo "Input already exists for day $day_input" >&2
    exit 1
fi

temp_file=$(mktemp "$input_dir/.clipboard.XXXXXX")
trap 'rm -f "$temp_file"' EXIT

pbpaste > "$temp_file"
if [[ ! -s "$temp_file" ]]; then
    echo "Clipboard is empty; no file created." >&2
    exit 1
fi

mv "$temp_file" "$target"
trap - EXIT
printf 'Created %s\n' "$target"
