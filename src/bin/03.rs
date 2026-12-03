// Day 3 of advent of code in rust

use aoc_rust::read_input;
use std::collections::BTreeSet;

#[derive(Eq, Hash, PartialEq, Debug, Ord, PartialOrd)]
struct Coord {
    row: usize,
    col: usize,
}

fn main() {
    let input = read_input(3);

    let part1 = solve_part1(&input);
    let part2 = solve_part2(&input);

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
                    row: line_no,
                    col: col_no,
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
                && trees.contains(&Coord {
                    row: p1.row,
                    col: p2.col,
                })
                && trees.contains(&Coord {
                    row: p2.row,
                    col: p1.col,
                })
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
    p1.row < p2.row && p1.col < p2.col && (p2.row - p1.row) == (p2.col - p1.col)
}

fn solve_part2(input: &str) -> i64 {
    // opting for BTreeSet since we need ordered keys
    let mut trees: BTreeSet<Coord> = BTreeSet::new();
    // Step 1: Store all coords in a hashset for fast lookup
    for (line_no, line) in input.lines().enumerate() {
        for (col_no, ch) in line.chars().enumerate() {
            if ch == '#' {
                trees.insert(Coord {
                    row: line_no,
                    col: col_no,
                });
            }
        }
    }

    let mut iter = trees.iter();
    let mut count = 0_i64;

    while let Some(p1) = iter.next() {
        for p2 in iter.clone() {
            if check_rotated_square(p1, p2, &trees) {
                count += 1;
            }
        }
    }
    count / 2
}

// Api for part 2
fn check_rotated_square(p1: &Coord, p2: &Coord, trees: &BTreeSet<Coord>) -> bool {
    let r1 = p1.row as i64;
    let c1 = p1.col as i64;
    let r2 = p2.row as i64;
    let c2 = p2.col as i64;

    let dr = r2 - r1;
    let dc = c2 - c1;

    let r3 = r1 + r2 + dc;
    let c3 = c1 + c2 - dr;

    let r4 = r1 + r2 - dc;
    let c4 = c1 + c2 + dr;

    // Checking that the calculated coordinates are integers.
    if r3 % 2 != 0 || c3 % 2 != 0 || r4 % 2 != 0 || c4 % 2 != 0 {
        return false;
    }

    // Preventing negative coordinates from being cast to usize.
    if r3 < 0 || c3 < 0 || r4 < 0 || c4 < 0 {
        return false;
    }

    let p3 = Coord {
        row: (r3 / 2) as usize,
        col: (c3 / 2) as usize,
    };

    let p4 = Coord {
        row: (r4 / 2) as usize,
        col: (c4 / 2) as usize,
    };

    trees.contains(&p3) && trees.contains(&p4)
}
