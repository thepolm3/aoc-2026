use itertools::Itertools;

fn min_seq(text: &str) -> usize {
    'run: for run_size in 1..text.len() {
        for offset in 0..run_size {
            if !text
                .chars()
                .skip(offset)
                .step_by(run_size)
                .filter(|x| *x != '?')
                .all_equal()
            {
                continue 'run;
            }
        }
        return run_size;
    }
    text.len()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day4.txt").unwrap();
    let p1: usize = input.lines().map(min_seq).sum();
    dbg!(p1);

    let one_input: String = input.chars().filter(|&x| x != '\n' && x != '\r').collect();
    let p2: usize = min_seq(&one_input);
    dbg!(p2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tet_min_seq() {
        assert_eq!(min_seq("rgbrgbrgbr"), 3);
        assert_eq!(min_seq("?rv"), 2);
        assert_eq!(min_seq("o??v???y"), 5);
        assert_eq!(min_seq("??bg?v??"), 4);
        assert_eq!(min_seq("??b?????"), 1);
        assert_eq!(min_seq("???"), 1);
    }
}
