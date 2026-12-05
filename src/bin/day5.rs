use core::panic;
use std::{collections::HashSet, hash::Hash};

use itertools::{Itertools, repeat_n};

fn str_to_usize(s: &str) -> usize {
    s.parse::<usize>().unwrap()
}

#[derive(Clone, Copy, Hash)]
enum Operation {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(char, char),
    Oct,
}

impl Operation {
    fn from_str(s: &str) -> Self {
        if s == "oct" {
            return Self::Oct;
        }
        if s == "bksp" {
            return Self::Divide(10);
        }
        if let Some((a, b)) = s.split_once("->") {
            return Self::Replace(a.chars().next().unwrap(), b.chars().next().unwrap());
        }
        match s.chars().next() {
            Some('*') => Self::Multiply(s[1..].parse::<usize>().unwrap()),
            Some('/') => Self::Divide(s[1..].parse::<usize>().unwrap()),
            Some(_) => Self::Append(s.parse::<usize>().unwrap()),
            None => panic!("empty string passed!"),
        }
    }

    fn parse_array(s: &str) -> Vec<Self> {
        s.split(['[', ']'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(Self::from_str)
            .collect_vec()
    }

    fn apply(&self, to: usize) -> usize {
        match *self {
            Operation::Append(x) => to * 10 + x,
            Operation::Multiply(x) => to * x,
            Operation::Divide(x) => to / x,
            Operation::Replace(a, b) => str_to_usize(&to.to_string().replace(a, &b.to_string())),
            Operation::Oct => str_to_usize(&format!("{to:.o}")),
        }
    }
}

fn apply_array(start: usize, ops: &[&Operation]) -> usize {
    ops.iter().fold(start, |acc, op| op.apply(acc))
}

fn reached_with_steps(ops: &[Operation], n: usize) -> usize {
    repeat_n(ops.iter(), n)
        .multi_cartesian_product()
        .map(|vec| apply_array(0, &vec))
        .unique()
        .sum()
}

fn reach_any_number(ops: &[Operation]) -> usize {
    let mut reached = HashSet::new();

    let mut frontier = HashSet::from([0]);
    while !frontier.is_empty() {
        let mut next_frontier = HashSet::new();

        for x in &frontier {
            for op in ops {
                let result = op.apply(*x);
                if result <= 9999 && !reached.contains(&result) && !frontier.contains(&result) {
                    next_frontier.insert(result);
                }
            }
        }
        reached.extend(frontier);
        frontier = next_frontier;
    }
    reached.into_iter().sum()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day5.txt").unwrap();
    let ops = Operation::parse_array(&input);

    let p1 = reached_with_steps(&ops, 3);

    dbg!(p1);

    let p2 = reach_any_number(&ops);

    dbg!(p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reached_with_steps() {
        let ops = Operation::parse_array("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(reached_with_steps(&ops, 3), 4268);
    }

    #[test]
    fn test_reached_any_number() {
        let ops = Operation::parse_array("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(reach_any_number(&ops), 35_332_647);
    }
}
