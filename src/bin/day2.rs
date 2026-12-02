use std::collections::BTreeMap;

use itertools::Itertools;

const COLOURS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn colour_dist(c1: char, c2: char) -> usize {
    let i1 = COLOURS.iter().position(|&c| c == c1).unwrap();
    let i2 = COLOURS.iter().position(|&c| c == c2).unwrap();

    (i2 + 6 - i1 - 1).rem_euclid(6) + 1
}

fn main() {
    let input = std::fs::read_to_string("inputs/day2.txt").unwrap();
    let chars = ['r'].into_iter().chain(input.chars());
    let dist_table: BTreeMap<(char, char), usize> = COLOURS
        .iter()
        .copied()
        .cartesian_product(COLOURS)
        .map(|(a, b)| ((a, b), colour_dist(a, b)))
        .collect();

    let p1: usize = chars
        .clone()
        .tuple_windows()
        .map(|(a, b)| dist_table[&(a, b)])
        .sum();

    dbg!(p1);

    let counts = chars.counts_by(|x| x);

    // we always start at 'r'. Let's assume we have a sequence of at most one of each item. The
    // best way to sort it will be in reverse order, e.g rvbgyo, each of these being a distance
    // of 5. So if all items are present, this should be 55. The key insight comes from considering
    // what happens if one of these sequence is missing: e.g we have rvb[]yo. From b to y will be only
    // 4, so the missing item decreases the count by 1. So we can get the max distance from r to r by
    // multiplying the found elements by 5, and the unfound elements by -1.

    // In this problem, there is no need to return to r, so we can skip all elements at the end of the order
    // e.g if we have rvbgyo (=30), rvbgy (=25) whereas rvbgo (=24). This is what the `skip_while` is doing
    // we also ignore 'r' since we always start from 'r'.
    let dist: isize = COLOURS[1..]
        .iter()
        .skip_while(|x| !counts.contains_key(x))
        .map(|x| if counts.contains_key(x) { 5 } else { -1 })
        .sum();

    let run_dists = counts.values().map(|v| (v - 1) * 6).sum::<usize>();
    let p2 = isize::try_into(dist).map(|x: usize| x + run_dists).unwrap();

    dbg!(p2);
}
