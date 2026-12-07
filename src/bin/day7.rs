use std::collections::HashMap;

use itertools::{Either, Itertools};

#[derive(Clone, Copy, Debug)]
enum Position<'a> {
    Exact((isize, isize)),
    Relative(&'a str, (isize, isize)),
    Between(&'a str, &'a str),
}

impl Position<'_> {
    fn is_exact(&self) -> bool {
        matches!(self, Self::Exact(_))
    }
}

fn assume_positions_init<'a>(
    positions: impl IntoIterator<Item = Position<'a>>,
) -> impl Iterator<Item = (isize, isize)> {
    positions.into_iter().map(|position| {
        if let Position::Exact(coords) = position {
            coords
        } else {
            panic!("not init");
        }
    })
}

fn find_id_position(ids: &[&str], id: &str) -> usize {
    ids.iter().position(|id1| *id == **id1).unwrap()
}

fn resolve_position(index: usize, ids: &[&str], positions: &mut [Position]) -> (isize, isize) {
    let position = positions[index];
    let coords = match position {
        Position::Exact(coords) => coords,
        Position::Relative(id, (dx, dy)) => {
            let (x, y) = resolve_position(find_id_position(ids, id), ids, positions);
            (x + dx, y + dy)
        }
        Position::Between(id1, id2) => {
            let (x1, y1) = resolve_position(find_id_position(ids, id1), ids, positions);
            let (x2, y2) = resolve_position(find_id_position(ids, id2), ids, positions);
            (isize::midpoint(x1, x2), isize::midpoint(y1, y2))
        }
    };
    positions[index] = Position::Exact(coords);
    coords
}

fn parse_coord_pair(input: &str) -> (isize, isize) {
    let (left, right) = input
        .split_once(',')
        .expect("Coordinate pair must have comma");
    (
        left.trim().parse::<isize>().unwrap(),
        right.trim().parse::<isize>().unwrap(),
    )
}

fn parse(input: &str) -> (Vec<&str>, Vec<Position<'_>>) {
    let mut ids = Vec::new();
    let mut positions = Vec::new();

    for line in input.lines() {
        let (id, rest) = line.split_once(" is ").unwrap();

        let position = if let Some((coords, from)) = rest.split_once("from ") {
            Position::Relative(from, parse_coord_pair(coords))
        } else if let Some((a, b)) = rest.trim_prefix("between ").split_once(" and ") {
            Position::Between(a, b)
        } else {
            Position::Exact(parse_coord_pair(rest.trim_prefix("at ")))
        };
        ids.push(id);
        positions.push(position);
    }
    (ids, positions)
}
fn main() {
    let input = std::fs::read_to_string("inputs/day7.txt").unwrap();
    let (ids, mut positions) = parse(&input);

    let position = resolve_position(find_id_position(&ids, "SHOVEL"), &ids, &mut positions);

    println!("p1: {position:?}");

    let mut known_positions = HashMap::new();
    let mut relative_positions = Vec::new();
    let mut between_positions = Vec::new();

    for line in input.lines() {
        let (id, rest) = line.split_once(" is ").unwrap();

        if let Some((coords, from)) = rest.split_once("from ") {
            relative_positions.push((id, from, parse_coord_pair(coords)));
        } else if let Some((a, b)) = rest.trim_prefix("between ").split_once(" and ") {
            between_positions.push((2, [a, id, b]));
        } else {
            known_positions.insert(id, parse_coord_pair(rest.trim_prefix("at ")));
        }
    }

    loop {
        //dedup betweens
        let mut dups = Vec::new();
        for i in 0..between_positions.len() {
            'j: for j in i + 1..between_positions.len() {
                let (di, i_arr) = between_positions[i];
                let (dj, j_arr) = between_positions[j];
                for index_i in (0..3).permutations(3) {
                    for index_j in (0..3).permutations(3) {
                        let items_i = index_i.iter().map(|index| i_arr[*index]).collect_vec();
                        let items_j = index_j.iter().map(|index| j_arr[*index]).collect_vec();
                        if items_i[0] == items_j[0]
                            && items_i[1] == items_j[1]
                            && items_i[2] != items_j[2]
                        {
                            //we have two equal elements, and one nonequal.

                            //first case is that the nonequal elements are "in the same spot" as each other, i.e
                            // index_i[2] == index_j[2]. This means the definitions are the same
                            dups.push((i, items_i[2], items_j[2]));
                            break 'j;
                        }
                    }
                }
            }
        }
        println!("{dups:?}");
        if dups.is_empty() {
            break;
        }
        for (i, dup1, dup2) in dups.into_iter().rev() {
            if let Some(coords) = known_positions.get(dup1) {
                known_positions.insert(dup2, *coords);
                known_positions.remove(dup1);
            }
            for (id1, id2, _) in &mut relative_positions {
                if *id1 == dup1 {
                    *id1 = dup2;
                }
                if *id2 == dup1 {
                    *id2 = dup2;
                }
            }
            between_positions.swap_remove(i);
            for (d, [id1, id2, id3]) in &mut between_positions {
                if *id1 == dup1 {
                    *id1 = dup2;
                }
                if *id2 == dup1 {
                    *id2 = dup2;
                }
                if *id3 == dup1 {
                    *id3 = dup2;
                }
            }
        }
    }

    // known_positions.insert("FFCJSP", (0, 0));
    // known_positions.insert("JK", (0, 0));
    // known_positions.insert("VHTP", (0, 0));

    // known_positions.insert("HF", (0, 0));
    // known_positions.insert("QBN", (0, 0));
    let target = "X";
    let mut pre_len = 0;
    while pre_len != known_positions.len() && !known_positions.contains_key(target) {
        pre_len = known_positions.len();
        relative_positions.retain(|(id, from, (dx, dy))| {
            if let Some((x, y)) = known_positions.get(from) {
                known_positions.insert(id, (x + dx, y + dy));
            } else if let Some((x, y)) = known_positions.get(id) {
                known_positions.insert(from, (x - dx, y - dy));
            } else {
                return true;
            }
            false
        });

        between_positions.retain(|(d, [a, b, c])| {
            if let (Some((x1, y1)), Some((x2, y2))) =
                (known_positions.get(a), known_positions.get(b))
            {
                known_positions.insert(c, (x1 + (x2 - x1) / 2, y1 + (y2 - y1) / 2));
            } else if let (Some((x1, y1)), Some((x2, y2))) =
                (known_positions.get(b), known_positions.get(c))
            {
                known_positions.insert(a, (x1 - (x2 - x1) / 2, x1 - (y2 - y1) / 2));
            } else if let (Some((x1, y1)), Some((x2, y2))) =
                (known_positions.get(a), known_positions.get(c))
            {
                known_positions.insert(b, (isize::midpoint(*x1, *x2), isize::midpoint(*y1, *y2)));
            } else {
                return true;
            }
            false
        });
    }
    println!("{}", known_positions.len());
    dbg!(known_positions.contains_key("SHOVEL"));
    dbg!(known_positions.contains_key("X"));
}
