use std::convert::identity;

use itertools::Itertools;
fn main() {
    let input = std::fs::read_to_string("inputs/day1.txt").unwrap();
    let parsed = input.lines().map(|l| l.parse::<usize>().unwrap());

    // get a sorted list of pairs, (n, count)
    let sorted = parsed
        .counts_by(identity)
        .into_iter()
        .sorted_by_key(|(_, b)| *b)
        .collect_vec();

    let p1: usize = sorted.iter().rev().take(3).map(|(x, _count)| x).product();

    dbg!(p1);

    let p2: usize = sorted.iter().take(3).map(|(x, _count)| x).product();
    dbg!(p2);
}
