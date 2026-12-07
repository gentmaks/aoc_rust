// Day 7 of advent of code in rust

use aoc_rust::read_input;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Coord {
    x: i64,
    y: i64,
}

#[derive(Debug, Clone)]
enum NodeDef {
    Fixed(Coord),

    Offset { from: String, dx: i64, dy: i64 },

    Midpoint { a: String, b: String },
}

struct Graph {
    nodes: HashMap<String, NodeDef>,
}

impl Graph {
    fn resolve(&self, name: &str) -> Coord {
        match self.nodes.get(name).expect("unknown node") {
            NodeDef::Fixed(coord) => *coord,

            NodeDef::Offset { from, dx, dy } => {
                let base = self.resolve(from);
                Coord {
                    x: base.x + dx,
                    y: base.y + dy,
                }
            }

            NodeDef::Midpoint { a, b } => {
                let left = self.resolve(a);
                let right = self.resolve(b);
                Coord {
                    x: (left.x + right.x) / 2,
                    y: (left.y + right.y) / 2,
                }
            }
        }
    }
}

fn main() {
    let input = read_input(7);

    let part1 = solve_part1(&input);
    // let part2 = solve_part2(&input);

    println!("Part 1: {part1:?}");
    // println!("Part 2: {part2}");
}

fn solve_part1(input: &str) -> Coord {
    let mut graph = Graph {
        nodes: HashMap::new(),
    };

    for line in input.lines() {
        let chunks = line.split_whitespace().collect::<Vec<_>>();

        match chunks[2] {
            "between" => {
                let a = chunks[3].to_owned();
                let b = chunks[5].to_owned();
                let name = chunks[0].to_owned();
                graph.nodes.insert(name, NodeDef::Midpoint { a, b });
            }
            "at" => {
                let (x, y) = chunks[3]
                    .split_once(',')
                    .expect("fixed coordinate must contain a comma");
                let x = x.parse::<i64>().expect("invalid x coordinate");
                let y = y.parse::<i64>().expect("invalid y coordinate");
                let name = chunks[0].to_owned();
                graph.nodes.insert(name, NodeDef::Fixed(Coord { x, y }));
            }
            _ => {
                let (dx, dy) = chunks[2]
                    .split_once(',')
                    .expect("offset must contain a comma");
                let dx = dx.parse::<i64>().expect("invalid x offset");
                let dy = dy.parse::<i64>().expect("invalid y offset");
                let from = chunks[4].to_owned();
                let name = chunks[0].to_owned();
                graph.nodes.insert(name, NodeDef::Offset { from, dx, dy });
            }
        };
    }

    graph.resolve("SHOVEL")
}

// fn solve_part2(input: &str) -> i64 {
//     // Your sol_input
//     0
// }
