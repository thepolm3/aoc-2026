use std::collections::BTreeMap;

use itertools::Itertools;
fn main() {
    let input = std::fs::read_to_string("inputs/day1.txt").unwrap();
    let parsed = input.lines().map(|l| l.parse::<usize>().unwrap());

    let mut map: BTreeMap<usize, usize> = BTreeMap::new();

    for v in parsed {
        let e = map.entry(v).or_default();
        *e += 1;
    }
    let sorted = map.into_iter().sorted_by_key(|(_, b)| *b).collect_vec();
    let p1: usize = sorted
        .iter()
        .copied()
        .rev()
        .take(3)
        .map(|(a, _)| a)
        .product();

    dbg!(p1);

    let p2: usize = sorted.iter().copied().take(3).map(|(a, _)| a).product();
    dbg!(p2);
}
