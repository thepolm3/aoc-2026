use aoc_2026::rangemap::{RangeMap, SimpleRange};

fn main() {
    let mut rangemap = RangeMap::default();
    dbg!(rangemap.map(0));
    rangemap.negate_range();
    rangemap.map_range_smaller_or_equal(30, |neg, range| RangeMap::simple_add(*neg, range, 50));
    dbg!(&rangemap);
    dbg!(rangemap.map(-1));
    dbg!(rangemap.map(0));
    dbg!(rangemap.map(1));
    dbg!(rangemap.map(2));
    dbg!(rangemap.map(29));
    dbg!(rangemap.map(30));
    dbg!(rangemap.map(31));
}
