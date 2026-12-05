use core::panic;
use std::{collections::HashSet, hash::Hash};

use itertools::{Itertools, repeat_n};

use crate::Operation::Multiply;

#[derive(Clone, Debug)]
enum StringOrUsize {
    String(String),
    Usize(usize),
}

impl StringOrUsize {
    fn as_usize(&self) -> usize {
        match self {
            StringOrUsize::String(s) => s.parse::<usize>().unwrap(),
            StringOrUsize::Usize(x) => *x,
        }
    }

    fn as_string(self) -> String {
        match self {
            StringOrUsize::String(s) => s,
            StringOrUsize::Usize(x) => x.to_string(),
        }
    }

    fn str_len(&self) -> usize {
        match self {
            StringOrUsize::String(x) => x.len(),
            StringOrUsize::Usize(x) => x.to_string().len(),
        }
    }
}

#[derive(Clone, Copy, Hash)]
enum Operation {
    Append(char),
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
            Some(n) => Self::Append(n),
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

    fn apply(&self, to: StringOrUsize) -> StringOrUsize {
        match *self {
            Operation::Append(x) => {
                let mut s = to.as_string();
                s.push(x);
                StringOrUsize::String(s)
            }
            Multiply(x) => StringOrUsize::Usize(to.as_usize() * x),
            Operation::Divide(x) => StringOrUsize::Usize(to.as_usize() / x),
            Operation::Replace(a, b) => {
                StringOrUsize::String(to.as_string().replace(a, &b.to_string()))
            }
            Operation::Oct => StringOrUsize::String(format!("{:.o}", to.as_usize())),
        }
    }
}

fn apply_array(start: usize, ops: &[&Operation]) -> usize {
    ops.iter()
        .fold(StringOrUsize::Usize(start), |acc, op| op.apply(acc))
        .as_usize()
}
fn reached_with_steps(ops: &[Operation], n: usize) -> usize {
    repeat_n(ops.iter(), n)
        .multi_cartesian_product()
        .map(|vec| apply_array(0, &vec))
        .unique()
        .sum()
}

fn reach_any_number(ops: &[Operation]) -> usize {
    let mut reachable = HashSet::from([0usize]);

    let mut next_reachable = HashSet::new();
    loop {
        if reachable == next_reachable {
            return reachable.iter().sum();
        }
        std::mem::swap(&mut reachable, &mut next_reachable);

        for x in &reachable {
            for op in ops {
                let result = op.apply(StringOrUsize::Usize(*x));
                if result.str_len() <= 4 {
                    next_reachable.insert(result.as_usize());
                }
            }
        }
    }
    0
}

fn main() {
    let input = std::fs::read_to_string("inputs/day5.txt").unwrap();
    let ops = Operation::parse_array(&input);

    let p1 = reached_with_steps(&ops, 3);

    dbg!(p1);

    let p2 = reach_any_number(&ops);

    dbg!(p2);
}
