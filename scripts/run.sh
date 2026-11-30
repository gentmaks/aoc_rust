#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
    echo "Usage: ./run <file.rs>" >&2
    exit 2
fi

source_file=$1
if [[ $source_file != *.rs ]]; then
    echo "Expected a Rust source file ending in .rs: $source_file" >&2
    exit 2
fi
if [[ ! -f $source_file ]]; then
    echo "File not found: $source_file" >&2
    exit 1
fi

executable=${source_file##*/}
executable=${executable%.rs}
rustc "$source_file" -o "$executable"
exec "./$executable"
