#!/usr/bin/env bash

for day in {1..25}; do
    printf '// Day %s of advent of code in rust\n' "$day" > "${day}.rs"
done
