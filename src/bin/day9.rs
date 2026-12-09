use std::collections::{HashMap, HashSet};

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

const CONNECTION_MAP: [([usize; 2], char); 6] = [
    ([0, 1], 'L'),
    ([0, 2], '|'),
    ([0, 3], 'J'),
    ([1, 2], 'F'),
    ([1, 3], '-'),
    ([2, 3], '7'),
];

fn get_connection(connections_nesw: &[char; 4]) -> char {
    let forced = (0..4)
        .filter(|&i| CONNECTIONS_TO_NESW[i].contains(&connections_nesw[i]))
        .collect_vec();
    let blocked = (0..4)
        .filter(|&i| BLOCKS_NESW[i].contains(&connections_nesw[i]))
        .collect_vec();

    for (dirs, char) in CONNECTION_MAP {
        //if we can connect to both, we must, or if we can't connect to the other two, we must
        if dirs.into_iter().all(|dir| forced.contains(&dir))
            || [0, 1, 2, 3]
                .iter()
                .filter(|dir| !dirs.contains(*dir))
                .all(|dir| blocked.contains(dir))
        {
            return char;
        }
    }
    //if we're not forced, we're free
    '.'
}

fn fill_out(grid: &mut Grid) {
    let positions: Vec<_> = grid.positions().collect();
    loop {
        let mut changed = false;
        for &pos @ (x, y) in &positions {
            if let Some('.') = grid.get(pos) {
                //NESW order
                let nbrs = Grid::orthogonal(pos).map(|pos| *grid.get(pos).unwrap_or(&'#'));
                let char = get_connection(&nbrs);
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

fn opposite_dir(dir: usize) -> usize {
    match dir {
        0 => 2,
        1 => 3,
        2 => 0,
        3 => 1,
        _ => panic!("invalid dir passed to opposite_dir"),
    }
}

fn has_closed_subloop(grid: &Grid) -> bool {
    let mut visited = HashSet::new();
    let mut n_loops = 0;
    let finished = !grid.enumerate().any(|(c, _)| *c == '.');
    for (c, position) in grid.enumerate() {
        if !visited.contains(&position) && !['.', '#'].contains(c) {
            let mut visited_this_loop = HashSet::new();
            //begin traversal
            let mut traverser = position;
            //start pointing north why not
            let mut direction = 0;

            //should always be true, no pipe leads off the board or into a wall
            'traverse: while let Some(&pipe) = grid.get(traverser) {
                //finished traversal
                if pipe == '.' {
                    break;
                }
                //found a loop
                if !visited_this_loop.insert(traverser) {
                    n_loops += 1;
                    break 'traverse;
                }
                direction = CONNECTION_MAP
                    .into_iter()
                    .find_map(|(dirs, c)| (pipe == c).then_some(dirs))
                    .unwrap()
                    .into_iter()
                    .find(|&d| d != opposite_dir(direction)) //find the direction that isn't opposite
                    .unwrap();
                traverser = Grid::orthogonal(traverser)[direction];
            }
            visited.extend(visited_this_loop);
        }
    }
    //a finished grid is permitted one loop, as a treat
    finished && n_loops > 1 || !finished && n_loops > 0
}

fn possible_connections(grid: &Grid, pos: (isize, isize)) -> Vec<char> {
    let nbrs = Grid::orthogonal(pos).map(|x| grid.get(x).unwrap_or(&'#'));
    let possible_directions = (0..4)
        .into_iter()
        .filter(|&dir| nbrs[dir] == &'.' || CONNECTIONS_TO_NESW[dir].contains(nbrs[dir]))
        .collect_vec();
    let forced_directions = (0..4)
        .into_iter()
        .filter(|&dir| CONNECTIONS_TO_NESW[dir].contains(nbrs[dir]))
        .collect_vec();
    CONNECTION_MAP
        .into_iter()
        .filter_map(|(dirs, c)| {
            (forced_directions.iter().all(|dir| dirs.contains(dir))
                && dirs
                    .into_iter()
                    .all(|dir| possible_directions.contains(&dir)))
            .then_some(c)
        })
        .collect()
}
// returns bool if the grid is complete and valid, false otherwise
fn complete(grid: &mut Grid) -> bool {
    fill_out(grid);
    if has_closed_subloop(grid) {
        return false;
    }
    let mut result = None;
    if let Some((_, position)) = grid.enumerate().find(|(c, _)| *c == &'.') {
        for candidate in possible_connections(grid, position) {
            let mut clone = grid.clone();
            clone.set(position, candidate);
            let finished = complete(&mut clone);
            if finished {
                result = Some(clone);
                break;
            }
        }
    } else {
        return true;
    }
    if let Some(clone) = result {
        *grid = clone;
        true
    } else {
        false
    }
}

fn main() {
    let print_times: HashMap<_, _> = TIME_TO_PRINT.into_iter().collect();
    let input = std::fs::read_to_string("inputs/day9.txt").unwrap();
    let mut grid = Grid::parse_str(&input);
    fill_out(&mut grid);
    let p1 = time_to_print(&grid, &print_times);
    dbg!(p1);
    let worked = complete(&mut grid);
    dbg!(worked);
    let p2 = time_to_print(&grid, &print_times);

    dbg!(p2);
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

    #[test]
    fn test_subloops() {
        let grid = Grid::parse_str(
            "F7.
LJ.",
        );
        assert!(has_closed_subloop(&grid));
        let grid = Grid::parse_str(
            "F7
LJ",
        );
        assert!(!has_closed_subloop(&grid));
        let grid = Grid::parse_str(
            "F-7
|#|
L-J",
        );
        assert!(!has_closed_subloop(&grid));

        let grid = Grid::parse_str(
            "F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ",
        );
        assert!(!has_closed_subloop(&grid));
        let grid = Grid::parse_str(
            "F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J",
        );

        assert!(!has_closed_subloop(&grid));
    }

    #[test]
    fn test_p2() {
        let mut grid = Grid::parse_str(
            "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ",
        );
        complete(&mut grid);

        assert!(complete(&mut grid));
        assert_eq!(
            grid,
            Grid::parse_str(
                "F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ"
            )
        );
        let mut grid = Grid::parse_str(
            "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
        );
        complete(&mut grid);
        assert_eq!(
            grid,
            Grid::parse_str(
                "F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J"
            )
        );
    }
}
