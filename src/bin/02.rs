// Day 2 of advent of code in rust

use aoc_rust::read_input;
use std::collections::HashMap;

const fn color_index(c: &char) -> i64 {
    match *c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => -1,
    }
}

fn main() {
    let input = read_input(2);

    let part1 = solve_part1(&input);
    let part2 = solve_part2(&input);

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}

fn solve_part1(input: &str) -> i64 {
    let mut prev: char = 'r';
    let mut tally: i64 = 0;
    let mut delta: i64;
    for curr in input.chars() {
        delta = add_tally(&prev, &curr);
        tally += if prev == curr { 6 } else { delta };
        prev = curr;
    }
    tally
}

fn add_tally(prev: &char, curr: &char) -> i64 {
    (color_index(curr) - color_index(prev)).rem_euclid(6)
}

fn solve_part2(input: &str) -> i64 {
    /*

    Can easily calculate the result if we know which characters are present
    and at what frequency then maximize the hop distance to diff characters
    afte exhausting all the same char groups yielding 6 * num_chars

    Simple bash script gave the following from which we can easily calculate
    the result mathematically but for the purpose of this chall can also solve
    this progrematically in rust :)

    Script: for char in r o y g b v; do printf '%s: ' "$char"; grep -o "$char" input/02.txt | wc -l; done

    r: 134
    o: 232
    y: 0
    g: 273
    b: 163
    v: 132

    */

    let mut count_map: HashMap<char, usize> = HashMap::new();
    for color in input.chars() {
        *count_map.entry(color).or_default() += 1;
    }

    let mut tally = 0_i64;
    let mut prev: char = 'r';

    // Next step is building vector of counts starting from r and going backwards
    // to maximize the score
    // Keep each color together (worth 6 per repeated color), then visit
    // the colors in the direction that gives the largest hop each time.
    for curr in ['r', 'v', 'b', 'g', 'y', 'o'] {
        let count = count_map.get(&curr).copied().unwrap_or_default() as i64;

        if count == 0 {
            continue;
        }

        tally += (count - 1) * 6;
        let delta = add_tally(&prev, &curr);
        tally += if prev == curr { 6 } else { delta };
        prev = curr;
    }

    tally
}
