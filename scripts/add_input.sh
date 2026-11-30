#!/usr/bin/env bash
set -euo pipefail


input_dir="input"
mkdir -p "$input_dir"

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

target="$input_dir/$((max + 1)).txt"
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
