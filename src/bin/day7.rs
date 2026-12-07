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
    eprintln!("{id}");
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

fn resolve_all_positions(ids: &[&str], mut positions: Vec<Position>) -> Vec<(isize, isize)> {
    while let Some(index) = positions.iter().position(|x| !x.is_exact()) {
        resolve_position(index, ids, &mut positions);
    }
    assume_positions_init(positions).collect()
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

fn parse<'a>(input: &'a str) -> (Vec<&'a str>, Vec<Position<'a>>) {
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

    let (x, y) = resolve_position(find_id_position(&ids, "FRJKTS"), &ids, &mut positions);

    println!("p2: {},{}", x + 112, y + 25);
}
