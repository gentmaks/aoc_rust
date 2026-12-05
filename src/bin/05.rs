// Day 5 of advent of code in rust

use std::collections::HashSet;
use std::collections::VecDeque;

#[derive(Copy, Clone, Debug)]
enum ActionType {
    Append,
    Multiply,
    Divide,
    Replace,
    Octal,
    Backspace,
}

#[derive(Clone, Debug)]
struct Action {
    action_type: ActionType,
    params: Vec<i64>,
}

impl Action {
    fn new(action_type: ActionType, params: Vec<i64>) -> Self {
        Self {
            action_type,
            params,
        }
    }

    fn execute(&self, current: i64) -> i64 {
        match (self.action_type, self.params.as_slice()) {
            (ActionType::Append, [digit]) => Self::append(current, *digit),
            (ActionType::Multiply, [factor]) => Self::multiply(current, *factor),
            (ActionType::Divide, [divisor]) => Self::divide(current, *divisor),
            (ActionType::Replace, [from, to]) => Self::replace(current, *from, *to),
            (ActionType::Octal, []) => Self::octal(current),
            (ActionType::Backspace, []) => Self::backspace(current),
            (action_type, params) => panic!(
                "invalid parameters for {action_type:?}: expected the action's required arity, got {}",
                params.len()
            ),
        }
    }

    fn append(current: i64, digit: i64) -> i64 {
        current * 10 + digit
    }

    fn multiply(current: i64, factor: i64) -> i64 {
        current * factor
    }

    fn divide(current: i64, divisor: i64) -> i64 {
        current / divisor
    }

    fn replace(current: i64, from: i64, to: i64) -> i64 {
        current
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse()
            .expect("replacing digits should produce a valid i64")
    }

    fn octal(current: i64) -> i64 {
        format!("{current:o}")
            .parse::<i64>()
            .expect("the octal representation should fit in an i64")
    }

    fn backspace(current: i64) -> i64 {
        current / 10
    }
}

// [/3] [1->9] [oct] [*5] [2] [0->9] [3] [bksp] [*9]
// Indexed from 0, this gives us the different (Action, params) pairs to execute.
fn main() {
    let actions = [
        Action::new(ActionType::Divide, vec![3]),
        Action::new(ActionType::Replace, vec![1, 9]),
        Action::new(ActionType::Octal, vec![]),
        Action::new(ActionType::Multiply, vec![5]),
        Action::new(ActionType::Append, vec![2]),
        Action::new(ActionType::Replace, vec![0, 9]),
        Action::new(ActionType::Append, vec![3]),
        Action::new(ActionType::Backspace, vec![]),
        Action::new(ActionType::Multiply, vec![9]),
    ];

    let permutations = generate_permutations(&actions);
    let part1 = solve_part1(permutations);
    let part2 = solve_part2(&actions);

    println!("Answer to part 1 is {part1}");
    println!("Answer to part 2 is {part2}");
}

fn solve_part1(permutations: Vec<Vec<Action>>) -> i64 {
    let results: HashSet<i64> = permutations
        .into_iter()
        .map(|permutation| {
            permutation
                .iter()
                .fold(0_i64, |current, action| action.execute(current))
        })
        .collect();

    results.into_iter().sum()
}

// API for part 1..
fn generate_permutations(actions: &[Action]) -> Vec<Vec<Action>> {
    fn dfs(actions: &[Action], current: &mut Vec<Action>, permutations: &mut Vec<Vec<Action>>) {
        permutations.push(current.clone());

        if current.len() == 3 {
            return;
        }

        for action in actions {
            current.push(action.clone());
            dfs(actions, current, permutations);
            current.pop();
        }
    }

    let mut permutations = Vec::new();
    let mut current = Vec::new();
    dfs(actions, &mut current, &mut permutations);
    permutations
}

fn solve_part2(actions: &[Action]) -> i64 {
    let mut queue = VecDeque::from([0_i64]);
    let mut seen = HashSet::from([0_i64]);
    while let Some(current) = queue.pop_front() {
        for action in actions {
            let cand = action.execute(current);
            let next = if cand > 9999 { current } else { cand };
            if seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    seen.into_iter().sum()
}
