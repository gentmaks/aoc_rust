// Day 1 of advent of code in rust

use std::collections::HashMap;
use std::fs;

fn main() {
    let input = fs::read_to_string("input/1.txt").expect("Failed to read input");

    let part1 = solve_part1(&input);
    let part2 = solve_part2(&input);

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}

fn solve_part1(input: &str) -> i32 {
    let lines = input.lines();
    let mut freq_map: HashMap<&str, i32> = HashMap::new();
    for line in lines.into_iter() {
        *freq_map.entry(line).or_insert(0) += 1;
    }
    let mut items: Vec<(i32, &str)> = Vec::new();
    for (key, value) in &freq_map {
        items.push((*value, key));
    }
    items.sort();
    let mut product = 1;
    let last_3 = &items[items.len() - 3..];
    for i in 0..=2 {
        let factor: i32 = last_3[i].1.parse().unwrap();
        product *= factor
    }
    // println!("{:?}", items);
    product
}

fn solve_part2(input: &str) -> i32 {
    let lines = input.lines();
    let mut freq_map: HashMap<&str, i32> = HashMap::new();
    for line in lines.into_iter() {
        *freq_map.entry(line).or_insert(0) += 1;
    }
    let mut items: Vec<(i32, &str)> = Vec::new();
    for (key, value) in &freq_map {
        items.push((*value, key));
    }
    items.sort();
    let mut product = 1;
    let last_3 = &items[..3];
    for i in 0..=2 {
        let factor: i32 = last_3[i].1.parse().unwrap();
        product *= factor
    }
    println!("{:?}", items);
    product
}
