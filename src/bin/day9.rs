use std::collections::HashMap;

const TIME_TO_PRINT: [(char, usize); 6] =
    [('|', 2), ('-', 3), ('F', 5), ('7', 7), ('L', 11), ('J', 13)];

//order NSEW
const CONNECTIONS_TO_NESW: [[char; 3]; 4] = [
    ['|', 'F', '7'],
    ['-', '7', 'J'],
    ['|', 'J', 'L'],
    ['-', 'L', 'F'],
];

const BLOCKS_NESW: [[char; 4]; 4] = [
    ['-', 'L', 'J', '#'],
    ['|', 'L', 'F', '#'],
    ['-', 'F', '7', '#'],
    ['|', 'J', '7', '#'],
];
use aoc_2026::grid::Grid;
use itertools::Itertools;
fn time_to_print(grid: &Grid, print_times: &HashMap<char, usize>) -> isize {
    grid.enumerate()
        .map(|(c, (x, y))| {
            print_times.get(c).map_or_default(|u| *u).cast_signed() * (1 + x * 1000 + y)
        })
        .sum()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Connect {
    Yes,
    No,
    Unknown,
}
const CONNECTION_MAP: [([usize; 2], char); 6] = [
    ([0, 1], 'L'),
    ([0, 2], '|'),
    ([0, 3], 'J'),
    ([1, 2], 'F'),
    ([1, 3], '-'),
    ([2, 3], '7'),
];
fn get_connection(connections: &[Connect]) -> char {
    for (dirs, char) in CONNECTION_MAP {
        //if we can connect to both, we must
        if dirs.into_iter().all(|dir| connections[dir] == Connect::Yes) {
            return char;
        }
        //alternatively, if we can't connect to the other two, then we must
        if [0, 1, 2, 3]
            .into_iter()
            .filter(|x| !dirs.contains(x))
            .all(|dir| connections[dir] == Connect::No)
        {
            return char;
        }
    }
    '.'
}

fn fill_out(grid: &mut Grid) {
    let positions: Vec<_> = grid.positions().collect();
    loop {
        let mut changed = false;
        for &pos @ (x, y) in &positions {
            if let Some('.') = grid.get(pos) {
                //NESW order
                let connections = Grid::orthogonal(pos)
                    .iter()
                    .zip(CONNECTIONS_TO_NESW)
                    .zip(BLOCKS_NESW)
                    .map(|((&pos, connectors), blockers)| {
                        grid.get(pos).map_or(Connect::No, |c| {
                            if connectors.contains(c) {
                                Connect::Yes
                            } else if blockers.contains(c) {
                                Connect::No
                            } else {
                                Connect::Unknown
                            }
                        })
                    })
                    .collect_vec();
                let char = get_connection(&connections);
                if char != '.' {
                    changed = true;
                    grid.set(pos, char);
                }
            }
        }
        if !changed {
            break;
        }
    }
}

fn main() {
    let print_times: HashMap<_, _> = TIME_TO_PRINT.into_iter().collect();
    let input = std::fs::read_to_string("inputs/day9.txt").unwrap();
    let mut grid = Grid::parse_str(&input);
    fill_out(&mut grid);
    let p1 = time_to_print(&grid, &print_times);
    dbg!(p1);
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_evaluator() {
        let print_times = TIME_TO_PRINT.iter().copied().collect();
        let input = "F-7
|#|
L-J";
        assert_eq!(time_to_print(&Grid::parse_str(input), &print_times), 50104);

        let input = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

        assert_eq!(
            time_to_print(&Grid::parse_str(input), &print_times),
            1_853_455
        );
    }
    #[test]
    fn test_p1() {
        let input = "...#..
......
F...F.
L..7..
......
...#..";

        let mut input = Grid::parse_str(input);

        let output = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

        let output = Grid::parse_str(output);
        fill_out(&mut input);
        assert_eq!(input, output);

        let input = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

        let mut input = Grid::parse_str(input);

        let output = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

        let output = Grid::parse_str(output);
        fill_out(&mut input);

        assert_eq!(input, output);
    }
}
