// Day 1 of advent of code in rust

use aoc_rust::read_input;
use std::collections::HashMap;

type Frequency = (usize, i64);

fn main() {
    let input = read_input(1);
    let frequencies = ranked_frequencies(&input);
    println!("Part 1: {}", solve_part1(&frequencies));
    println!("Part 2: {}", solve_part2(&frequencies));
}

fn ranked_frequencies(input: &str) -> Vec<Frequency> {
    let mut counts: HashMap<i64, usize> = HashMap::new();

    for line in input.lines() {
        let value: i64 = line
            .parse()
            .unwrap_or_else(|_| panic!("Expected an integer, got {line:?}"));

        *counts.entry(value).or_default() += 1;
    }
    let mut frequencies: Vec<Frequency> = counts
        .into_iter()
        .map(|(value, count)| (count, value))
        .collect();
    frequencies.sort_unstable();
    frequencies
}

fn solve_part1(frequencies: &[Frequency]) -> i64 {
    require_at_least_three(frequencies);

    product_of_values(&frequencies[frequencies.len() - 3..])
}

fn solve_part2(frequencies: &[Frequency]) -> i64 {
    require_at_least_three(frequencies);

    product_of_values(&frequencies[..3])
}

fn product_of_values(frequencies: &[Frequency]) -> i64 {
    frequencies.iter().map(|&(_, value)| value).product()
}

fn require_at_least_three(frequencies: &[Frequency]) {
    assert!(
        frequencies.len() >= 3,
        "Expected at least three distinct numbers"
    );
}
