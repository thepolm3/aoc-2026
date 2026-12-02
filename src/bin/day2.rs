use std::collections::BTreeMap;

use itertools::Itertools;

const COLOURS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn colour_dist(c1: char, c2: char) -> usize {
    let i1 = COLOURS.iter().position(|&c| c == c1).unwrap();
    let i2 = COLOURS.iter().position(|&c| c == c2).unwrap();

    // in isize, it's simply i2 - i1, then we add 6 if it's negative.
    // rem_euclid returns values in [0, 5] but we want [1,6] so we sub one before
    // the division, then add it back in.

    // this does the same thing as isizes would be but keeps it positive only
    // proof: (i2 + 6) >= 6 >= i1 + 1
    (i2 + 6 - i1 - 1).rem_euclid(6) + 1
}

fn main() {
    let input = std::fs::read_to_string("inputs/day2.txt").unwrap();

    // we always "start" at red, which is equivalent to adding r to the sequence
    // since we're about to consider pairs, the first pair will always be ('r', x)
    let chars = ['r']
        .into_iter()
        .chain(input.chars())
        .filter(|x| COLOURS.contains(x)); //strip newlines or spaces or other rubbish

    let p1: usize = chars
        .clone()
        .tuple_windows()
        .map(|(a, b)| colour_dist(a, b))
        .sum();

    dbg!(p1);

    let counts = chars.counts_by(|x| x);

    // we always start at 'r'. Let's assume we have a sequence of every item. The
    // best way to sort it will be in reverse order, e.g rvbgyo, each of these being a distance
    // of 5. So if all items are present, this should be 30.

    // Considering runs with _at most_ one of each item. The key insight comes from considering
    // what happens if one of these sequence is missing: e.g we have rvb[]yo. From b to y will be only
    // 4, so missing out item decreases the count by 1. So we can get the max distance from r by
    // multiplying the found elements by 5, and the unfound elements by -1.

    // In this problem, there is no need to return to r, so we can skip all elements at the 'end' of the order
    // e.g if we have rvbgyo (=30), rvbgy (=25) whereas rvbgo (=24). This is what the `skip_while` is doing
    // we also ignore 'r' for the same reason. If we returned to r we would include both of these.
    let dist: isize = COLOURS[1..]
        .iter()
        .skip_while(|x| !counts.contains_key(x))
        .map(|x| if counts.contains_key(x) { 5 } else { -1 })
        .sum();

    // now we've solved the case for at most one value, the key insight is that the general case
    // will _always_ consist of runs in the optimal order. Thus, for a run (e.g rrrrrr) to get
    // the internal distance we just need to multiply the number of pairs (length minus one)
    // with 6.
    let run_dists = counts.values().map(|v| (v - 1) * 6).sum::<usize>();

    //part 2 is the sum of the inter-run distance and the transition distance.
    let p2 = isize::try_into(dist).map(|x: usize| x + run_dists).unwrap();

    dbg!(p2);
}
