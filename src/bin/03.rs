// Day 3 of advent of code in rust

use aoc_rust::read_input;
use std::collections::BTreeSet;

#[derive(Eq, Hash, PartialEq, Debug, Ord, PartialOrd)]
struct Coord {
    x: usize,
    y: usize,
}

fn main() {
    let input = read_input(3);

    let part1 = solve_part1(&input);
    let part2 = solve_part1(&input);

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}

fn solve_part1(input: &str) -> i64 {
    // opting for BTreeSet since we need ordered keys
    let mut trees: BTreeSet<Coord> = BTreeSet::new();
    // Step 1: Store all coords in a hashset for fast lookup
    for (line_no, line) in input.lines().enumerate() {
        for (col_no, ch) in line.chars().enumerate() {
            if ch == '#' {
                trees.insert(Coord {
                    x: line_no,
                    y: col_no,
                });
            }
        }
    }
    // Step 2: Iterate over all distinct pairs of points where the following holds:
    // p1.x < p2.x && p1.y < p2.y

    let mut iter = trees.iter();
    let mut count = 0_i64;
    while let Some(p1) = iter.next() {
        for p2 in iter.clone() {
            if check_corners_square(p1, p2)
                && trees.contains(&Coord { x: p1.x, y: p2.y })
                && trees.contains(&Coord { x: p2.x, y: p1.y })
            {
                println!("p1: {p1:?}, p2: {p2:?}");
                count += 1;
            }
        }
    }
    count
}

// Api for part 1
fn check_corners_square(p1: &Coord, p2: &Coord) -> bool {
    p1.x < p2.x && p1.y < p2.y && (p2.x - p1.x) == (p2.y - p1.y)
}

// fn solve_part2(input: &str) -> i64 {
//     // Your sol_input
//     0
// }
