// Day 3 of advent of code in rust

use aoc_rust::read_input;
use std::cmp::max;
use std::collections::BTreeSet;

#[derive(Eq, Hash, PartialEq, Debug, Ord, PartialOrd)]
struct Coord {
    row: usize,
    col: usize,
}

struct Dim {
    row_count: usize,
    col_count: usize,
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
    let mut max_row: usize = 0;
    let mut max_col: usize = 0;
    for (line_no, line) in input.lines().enumerate() {
        max_row = max(max_row, line_no);
        for (col_no, ch) in line.chars().enumerate() {
            if ch == '#' {
                trees.insert(Coord {
                    row: line_no,
                    col: col_no,
                });
            }
            max_col = max(max_col, col_no);
        }
    }

    let dimensions = Dim {
        row_count: max_row,
        col_count: max_col,
    };

    let mut iter = trees.iter();
    let mut count = 0_i64;

    while let Some(p1) = iter.next() {
        for p2 in iter.clone() {
            // Ensure p1 is above p2.
            let (p1, p2) = if p1.row < p2.row { (p1, p2) } else { (p2, p1) };

            // Ensure p1 is strictly above and to the left of p2.
            if p1.row >= p2.row || p1.col >= p2.col {
                continue;
            }

            if !check_corners_square(p1, p2) {
                continue;
            }

            let top_left = p1;
            let bottom_right = p2;

            let top_right = Coord {
                row: p1.row,
                col: p2.col,
            };

            let bottom_left = Coord {
                row: p2.row,
                col: p1.col,
            };

            if trees.contains(&top_right) && trees.contains(&bottom_left) {
                count += check_all_rotations(
                    top_left,
                    &top_right,
                    &bottom_left,
                    bottom_right,
                    &dimensions,
                    &trees,
                ) + 1;
            }
        }
    }

    count
}

// Api for part 2
fn check_all_rotations(
    top_left: &Coord,
    top_right: &Coord,
    bottom_left: &Coord,
    bottom_right: &Coord,
    dimensions: &Dim,
    trees: &BTreeSet<Coord>,
) -> i64 {
    let mut internal_cntr = 0_i64;
    let side_length = top_right.col - top_left.col;

    for offset in 1..side_length {
        let check_tl = Coord {
            row: top_left.row,
            col: top_left.col + offset,
        };

        let check_tr = Coord {
            row: top_right.row + offset,
            col: top_right.col,
        };

        let check_bl = Coord {
            row: bottom_left.row - offset,
            col: bottom_left.col,
        };

        let check_br = Coord {
            row: bottom_right.row,
            col: bottom_right.col - offset,
        };

        if check_tl.col >= dimensions.col_count || check_tr.row >= dimensions.row_count {
            break;
        }

        if trees.contains(&check_tl)
            && trees.contains(&check_tr)
            && trees.contains(&check_bl)
            && trees.contains(&check_br)
        {
            internal_cntr += 1;
        }
    }

    internal_cntr
}
