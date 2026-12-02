// Day 2 of advent of code in rust

use aoc_rust::read_input;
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

    println!("input {input}");
    let part1 = solve_part1(&input);
    // let part2solve_part1rinputput);

    println!("Part 1: {part1}");
    // println!("Part 2: {part2}");
}

fn solve_part1(input: &str) -> i64 {
    let mut prev: char = 'r';
    let mut tally: i64 = 0;
    let mut delta: i64;
    for curr in input.chars() {
        delta = add_tally(&prev, &curr);
        tally += if prev == curr { 6 } else { delta };
        println!("prev: {prev}, curr: {curr}, delta: {delta}");
        prev = curr;
    }
    tally
}

fn add_tally(prev: &char, curr: &char) -> i64 {
    (color_index(curr) - color_index(prev)).rem_euclid(6)
}

// fn solve_part2(_input: &str) -> i64 {
//     // Your sol_inputt
//     0
// }
