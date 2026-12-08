#![allow(clippy::cast_precision_loss)]
use itertools::Itertools;

fn range_map_end(l: usize, n: f64) -> f64 {
    n * (n + 1.) / 2. + l as f64
}

fn range_map_inv(l: usize, n: f64) -> f64 {
    ((2. * n - 2. * l as f64 + 0.25).sqrt() - 0.5).ceil()
}

fn reduce_once(l: usize, n: f64) -> f64 {
    if n <= l as f64 {
        return n;
    }

    let reduced_floor = range_map_inv(l, n);

    let range_end = range_map_end(l, reduced_floor);

    let offset = range_end - n;

    reduced_floor + offset
}

fn reduced(l: usize, mut n: f64) -> f64 {
    while n > l as f64 {
        n = reduce_once(l, n);
    }
    n
}

fn append_next_char(seed: &str, to: &mut String, index: f64) {
    //reduced gives a number at most seed.len(), so guaranteed to fit inside a usize.
    #[allow(clippy::cast_possible_truncation)]
    #[allow(clippy::cast_sign_loss)]
    let index = reduced(seed.len(), index) as usize - 1;
    to.push_str(&seed[index..=index]);
}

fn get_password(seed: &str, start: u64, len: u64) -> String {
    let mut s = String::new();
    for c in start..(start + len) {
        append_next_char(seed, &mut s, c as f64);
    }
    s
}

fn main() {
    let input = std::fs::read_to_string("inputs/day8.txt").unwrap();
    let lines: [&str; 3] =
        Option::expect(input.lines().collect_array(), "more than 3 lines in input!");
    let seed = lines[0].strip_prefix("Seed: ").expect("no seed!");
    let start = lines[1]
        .strip_prefix("Password start: ")
        .expect("no password start!")
        .parse::<u64>()
        .unwrap();
    let len = lines[2]
        .strip_prefix("Password length: ")
        .expect("no password start!")
        .parse::<u64>()
        .unwrap();
    let p1 = get_password(seed, start, len);

    dbg!(p1);

    let p2 = get_password(seed, start + 100_000_000_000_000, len);

    dbg!(p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_range_end() {
        for [test, expected] in [[1, 7], [2, 9], [3, 12], [4, 16], [5, 21]] {
            assert_eq!(range_map_end(6, test.into()), expected.into());
        }
    }

    #[test]
    fn test_range_map_inverses() {
        for t in 1..500_000 {
            let t = t.into();
            let s = range_map_end(6, t);
            let t2 = range_map_inv(6, s);

            assert!((t - t2).abs() < f64::EPSILON);
        }

        for s in 7..500_000 {
            let s = s.into();
            let t = range_map_inv(6, s);
            let s_floor = range_map_end(6, t - 1.) + 1.;
            let s_ceil = range_map_end(6, t);

            assert!(s_floor <= s);
            assert!(s <= s_ceil);
        }
    }

    #[test]
    fn test_reduce_once() {
        for [test, expected] in [[8, 3], [9, 2], [10, 5], [11, 4], [12, 3], [13, 7]] {
            assert_eq!(reduce_once(6, test.into()), expected.into());
        }
    }

    #[test]
    fn test_p1() {
        assert_eq!(get_password("abcde", 60, 8), "dceacbed");
    }
}
