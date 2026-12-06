// Day 6 of advent of code in rust

use aoc_rust::read_input;
use std::collections::HashMap;
use std::collections::VecDeque;

fn main() {
    let input = read_input(6);
    let part1 = solve_part1(&input);
    // let part2 = solve_part2(&input);

    println!("Part 1: {part1}");
    // println!("Part 2: {part2}");
}

fn solve_part1(input: &str) -> i64 {
    let mut graph: HashMap<String, Vec<String>> = HashMap::new();
    let mut valence: HashMap<String, i64> = HashMap::new();
    for line in input.lines() {
        let (from, destinations) = line.split_once('-').expect("expected `from-to1,to2,...`");

        for to in destinations.split(',') {
            graph
                .entry(from.to_owned())
                .or_default()
                .push(to.to_owned());

            graph
                .entry(to.to_owned())
                .or_default()
                .push(from.to_owned());

            *valence.entry(from.to_owned()).or_default() += 1;
            *valence.entry(to.to_owned()).or_default() += 1;
        }
    }

    // Can perform topo-sort to peel off the vertices with valence 2 (which would be the corner
    // vertices of our square). This would make it so that we process the square layer by layer
    // starting from the outer one, until we are left with the single last element processed from
    // our deque, which is precisely the center of the square
    let mut queue: VecDeque<String> = valence
        .iter()
        .filter(|&(_, &degree)| degree == 2)
        .map(|(vertex, _)| vertex.clone())
        .collect();
    let mut last_processed = None;

    while let Some(vertex) = queue.pop_front() {
        last_processed = Some(vertex.clone());

        for neighbour in &graph[&vertex] {
            let degree = valence
                .get_mut(neighbour)
                .expect("every graph vertex must have a valence");
            *degree -= 1;

            if *degree == 2 {
                queue.push_back(neighbour.clone());
            }
        }
    }

    last_processed
        .expect("expected a non-empty grid")
        .parse()
        .expect("vertex identifiers must be integers")
}

// fn solve_part2(_input: &str) -> i64 {
//     // Your sol_input
//     0
// }
