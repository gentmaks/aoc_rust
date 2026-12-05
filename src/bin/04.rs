// Day 4 of advent of code in rust

use aoc_rust::read_input;

fn main() {
    let input = read_input(4);

    let part1 = solve_part1(&input);
    let part2 = solve_part2(&input);

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}

fn solve_part1(input: &str) -> i64 {
    let mut res = 0_i64;
    for line in input.lines() {
        let delta = get_shortest_matching(generate_subsets(line), line.chars().collect());
        res += delta
    }
    res
}

// Api for part 1
fn generate_subsets(seq: &str) -> Vec<Vec<char>> {
    //generating all subsets through recursive backtracking using dfs
    fn dfs(i: usize, seq: &[char], curr: &mut Vec<char>, res: &mut Vec<Vec<char>>) {
        if i == seq.len() {
            res.push(curr.clone());
            return;
        }
        // include
        curr.push(seq[i]);
        dfs(i + 1, seq, curr, res);

        //skip
        curr.pop();
        dfs(i + 1, seq, curr, res);
    }
    let chars: Vec<_> = seq.chars().collect();
    let mut res = Vec::new();
    let mut curr = Vec::new();

    dfs(0, &chars, &mut curr, &mut res);

    res
}

fn get_shortest_matching(subsets: Vec<Vec<char>>, line: Vec<char>) -> i64 {
    let mut shortest = i64::MAX;
    let mut found = false;
    let mut ideal = Vec::new();
    'start: for prefix in subsets {
        if prefix.is_empty() {
            continue;
        }
        for (i, char) in line.clone().into_iter().enumerate() {
            if char != prefix[i.rem_euclid(prefix.len())] {
                continue 'start;
            }
        }
        let compare = prefix.len() as i64;
        if compare < shortest {
            found = true;
            shortest = compare;
            ideal = prefix;
        }
    }
    println!("shortest: {shortest}, ideal: {ideal:?}, line: {line:?}");
    if found { shortest } else { 0 }
}

fn solve_part2(_input: &str) -> i64 {
    0
}
