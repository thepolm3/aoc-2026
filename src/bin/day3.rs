use aoc_2026::grid::Grid;

fn squares(input: &str) -> isize {
    let grid = Grid::parse_str(input);
    let mut count = 0;
    for (cell, (x, y)) in grid.enumerate() {
        if *cell == '#' {
            for size in 1..(grid.width.cast_signed() - x).min(grid.height.cast_signed() - y) {
                let corners = [
                    grid.get((x + size, y)),
                    grid.get((x, y + size)),
                    grid.get((x + size, y + size)),
                ];

                if corners.iter().all(|x| *x == Some(&'#')) {
                    count += 1;
                }
            }
        }
    }

    count
}

fn squares_rotated(input: &str) -> isize {
    let grid = Grid::parse_str(input);
    let mut count = 0;
    for (cell, (x, y)) in grid.enumerate() {
        if *cell == '#' {
            for x_off in 1..(grid.width.cast_signed() - x) {
                let y_max = (grid.height.cast_signed() - x_off - y).min(x + 1);
                for y_off in 0..y_max {
                    let corners = [
                        grid.get((x + x_off, y + y_off)),
                        grid.get((x - y_off, y + x_off)),
                        grid.get((x + x_off - y_off, y + y_off + x_off)),
                    ];
                    if corners.iter().all(|x| *x == Some(&'#')) {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}
fn main() {
    let input = std::fs::read_to_string("inputs/day3.txt").unwrap();

    dbg!(squares(&input));
    dbg!(squares_rotated(&input));
}
#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_squares() {
        let input = "#...#
.....
.....
.....
#...#";
        assert_eq!(squares(input), 1);

        let input = "#..#
.##.
.##.
#..#";
        assert_eq!(squares(input), 2);

        let input = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(squares(input), 5);

        let input = "#####
#####
#####
#####
#####";
        assert_eq!(squares(input), 30);
    }

    #[test]
    fn test_squares_rotated() {
        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        assert_eq!(squares_rotated(input), 6);

        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(squares_rotated(input), 5);

        let input = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(squares_rotated(input), 196);
    }
}
