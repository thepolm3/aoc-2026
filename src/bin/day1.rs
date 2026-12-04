use std::convert::identity;

use itertools::Itertools;
fn main() {
    let input = std::fs::read_to_string("inputs/day1.txt").unwrap();
    let parsed = input.lines().map(|l| l.parse::<usize>().unwrap());

    // get counts
    let counts = parsed.counts_by(identity);

    let p1: usize = counts
        .iter()
        .k_smallest_relaxed_by_key(3, |x| x.1)
        .map(|x| x.0)
        .product();

    dbg!(p1);

    let p2: usize = counts
        .iter()
        .k_largest_relaxed_by_key(3, |x| x.1)
        .map(|x| x.0)
        .product();
    dbg!(p2);
}
