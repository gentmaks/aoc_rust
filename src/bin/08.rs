// Day 8 of advent of code in rust
use aoc_rust::read_input;

fn main() {
    let input = read_input(8);

    let part1 = solve_part1(&input);
    // let part2 = solve_part2(&input);

    println!("Part 1: {part1}");
    // println!("Part 2: {part2}");
}

fn solve_part1(input: &str) -> i64 {
    for line in input.lines() {
        println!("line: {line}");
    }
    0
}

// fn solve_part2(input: &str) -> i64 {
//     // Your sol_input
//     0
// }
