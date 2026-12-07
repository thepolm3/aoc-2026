use z3::{Solver, ast::Real};

#[derive(Clone, Copy, Debug)]
enum Position<'a> {
    Exact((i32, i32)),
    Relative(&'a str, (i32, i32)),
    Between(&'a str, &'a str),
}

fn find_id_position(ids: &[&str], id: &str) -> usize {
    ids.iter().position(|id1| *id == **id1).unwrap()
}

fn resolve_position(index: usize, ids: &[&str], positions: &mut [Position]) -> (i32, i32) {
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
            (i32::midpoint(x1, x2), i32::midpoint(y1, y2))
        }
    };
    positions[index] = Position::Exact(coords);
    coords
}

fn parse_coord_pair(input: &str) -> (i32, i32) {
    let (left, right) = input
        .split_once(',')
        .expect("Coordinate pair must have comma");
    (
        left.trim().parse::<i32>().unwrap(),
        right.trim().parse::<i32>().unwrap(),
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

    let (x, y) = resolve_position(find_id_position(&ids, "SHOVEL"), &ids, &mut positions);

    println!("p1: {x},{y}");

    let solver = Solver::new();

    for line in input.lines() {
        let (id, rest) = line.split_once(" is ").unwrap();
        let idx = z3::ast::Real::new_const(format!("{id}_x"));
        let idy = z3::ast::Real::new_const(format!("{id}_y"));

        if let Some((coords, from)) = rest.split_once("from ") {
            let (dx, dy) = parse_coord_pair(coords);
            let from_x = z3::ast::Real::new_const(format!("{from}_x"));
            let from_y = z3::ast::Real::new_const(format!("{from}_y"));
            solver.assert((idx - from_x).eq(Real::from_rational(dx.into(), 1)));
            solver.assert((idy - from_y).eq(Real::from_rational(dy.into(), 1)));
        } else if let Some((a, b)) = rest.trim_prefix("between ").split_once(" and ") {
            let ax = z3::ast::Real::new_const(format!("{a}_x"));
            let ay = z3::ast::Real::new_const(format!("{a}_y"));
            let bx = z3::ast::Real::new_const(format!("{b}_x"));
            let by = z3::ast::Real::new_const(format!("{b}_y"));
            solver.assert((ax + bx).eq(idx * Real::from_rational(2, 1)));
            solver.assert((ay + by).eq(idy * Real::from_rational(2, 1)));
        } else {
            let (x, y) = parse_coord_pair(rest.trim_prefix("at "));
            solver.assert(idx.eq(Real::from_rational(x.into(), 1)));
            solver.assert(idy.eq(Real::from_rational(y.into(), 1)));
        }
    }

    for [x, y] in solver.solutions(
        [
            z3::ast::Real::new_const("X_x"),
            z3::ast::Real::new_const("X_y"),
        ],
        false,
    ) {
        println!("p2: {:.0},{:.0}", x.approx_f64(), y.approx_f64());
    }
}
