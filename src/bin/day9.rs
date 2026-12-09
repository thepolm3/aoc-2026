use aoc_2026::grid::{EAST, Grid, NORTH, SOUTH, WEST, opposite_dir};
use arrayvec::ArrayVec;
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

const CONNECTION_MAP: [([usize; 2], char); 6] = [
    ([NORTH, EAST], 'L'),
    ([NORTH, SOUTH], '|'),
    ([NORTH, WEST], 'J'),
    ([EAST, SOUTH], 'F'),
    ([EAST, WEST], '-'),
    ([SOUTH, WEST], '7'),
];
use itertools::Itertools;
fn time_to_print(grid: &Grid, print_times: &HashMap<char, usize>) -> isize {
    grid.enumerate()
        .map(|(c, (x, y))| {
            print_times.get(c).map_or_default(|u| *u).cast_signed() * (1 + x * 1000 + y)
        })
        .sum()
}

fn possible_connections(grid: &Grid, pos: (isize, isize)) -> ArrayVec<char, 6> {
    let nbrs = Grid::orthogonal(pos).map(|x| grid.get(x).unwrap_or(&'#'));
    let possible_directions: ArrayVec<_, 4> = (0..4)
        .into_iter()
        .filter(|&dir| nbrs[dir] == &'.' || CONNECTIONS_TO_NESW[dir].contains(nbrs[dir]))
        .collect();
    let forced_directions: ArrayVec<_, 4> = (0..4)
        .into_iter()
        .filter(|&dir| CONNECTIONS_TO_NESW[dir].contains(nbrs[dir]))
        .collect();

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

fn fill_out(grid: &mut Grid) {
    let positions: Vec<_> = grid.positions().collect();
    loop {
        let mut changed = false;
        for &pos in &positions {
            if Some(&'.') == grid.get(pos)
                && let Ok(char) = possible_connections(grid, pos).into_iter().exactly_one()
            {
                changed = true;
                grid.set(pos, char);
            }
        }
        if !changed {
            break;
        }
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

// returns bool if the grid is complete and valid, false otherwise
fn complete(original_grid: Grid) -> Result<Grid, Grid> {
    let mut grid = original_grid.clone();
    fill_out(&mut grid);
    if has_closed_subloop(&grid) {
        return Err(original_grid);
    }
    if let Some(position) = grid.positions().find(|&pos| grid.get(pos) == Some(&'.')) {
        let original_char = *grid.get(position).unwrap();
        for candidate in possible_connections(&grid, position) {
            grid.set(position, candidate);
            match complete(grid) {
                Ok(grid) => return Ok(grid),
                Err(grid2) => {
                    grid = grid2;
                    grid.set(position, original_char);
                }
            }
        }
        Err(original_grid)
    } else {
        Ok(grid)
    }
}

fn main() {
    let print_times: HashMap<_, _> = TIME_TO_PRINT.into_iter().collect();
    let input = std::fs::read_to_string("inputs/day9.txt").unwrap();
    let mut grid = Grid::parse_str(&input);
    fill_out(&mut grid);
    let p1 = time_to_print(&grid, &print_times);
    dbg!(p1);
    if let Ok(grid) = complete(grid) {
        let p2 = time_to_print(&grid, &print_times);
        dbg!(p2);
    }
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
        let grid = Grid::parse_str(
            "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ",
        );

        assert_eq!(
            complete(grid).unwrap(),
            Grid::parse_str(
                "F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ"
            )
        );
        let grid = Grid::parse_str(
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
        assert_eq!(
            complete(grid).unwrap(),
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
