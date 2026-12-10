use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
};

use aoc_2026::grid::Grid;
use arrayvec::ArrayVec;
use itertools::Itertools;
use rustc_hash::FxHashSet;

fn find_all(grid: &Grid, c: char) -> ArrayVec<(isize, isize), 12> {
    grid.enumerate()
        .filter_map(|(&item, pos)| (item == c).then_some(pos))
        .collect()
}

fn find_then_empty(grid: &mut Grid, c: char) -> ArrayVec<(isize, isize), 12> {
    let found = find_all(grid, c);
    for pos in &found {
        grid.set(*pos, '.');
    }
    found
}

fn get_min_dists(grid: &Grid, from: (isize, isize)) -> Vec<Option<usize>> {
    let mut dists = vec![None; grid.height * grid.width];
    dists[grid.coords_to_index(from).unwrap()] = Some(0);
    let mut queue = VecDeque::from([from]);
    while let Some(position) = queue.pop_front() {
        let d = dists[grid.coords_to_index(position).unwrap()].unwrap();
        for nbr in Grid::orthogonal(position) {
            if grid.get(nbr) == Some(&'.') && dists[grid.coords_to_index(nbr).unwrap()].is_none() {
                dists[grid.coords_to_index(nbr).unwrap()] = Some(d + 1);
                queue.push_back(nbr);
            }
        }
    }
    dists
}

fn optimal_path(grid: &Grid, start: (isize, isize), end: (isize, isize)) -> Option<usize> {
    get_min_dists(grid, end)[grid.coords_to_index(start).unwrap()]
}

fn get_optimal_moves(grid: &Grid) -> usize {
    let mut grid = grid.clone();
    let starting = find_then_empty(&mut grid, '@');
    let targets = find_then_empty(&mut grid, 'S');

    (0..starting.len())
        .filter_map(|i| optimal_path(&grid, starting[i], targets[i]))
        .sum()
}

fn optimal_path2(
    grid: &Grid,
    start: &ArrayVec<(isize, isize), 12>,
    end: &ArrayVec<(isize, isize), 12>,
) -> Option<usize> {
    let mut visited = FxHashSet::with_hasher(rustc_hash::FxBuildHasher);
    let len = start.len();
    let distances_to_ends: Vec<_> = end.iter().map(|&e| get_min_dists(grid, e)).collect();
    let heuristic = |dimensions: &[(isize, isize)]| {
        dimensions
            .iter()
            .zip(&distances_to_ends)
            .filter_map(|(p, t)| t.get(grid.coords_to_index(*p).unwrap()).copied().unwrap())
            .max()
            .unwrap()
    };

    let d = heuristic(start);
    let mut frontier = BinaryHeap::from([Reverse((d, 0, start.clone()))]);
    while let Some(Reverse((_, steps, position))) = frontier.pop() {
        if position == *end {
            return Some(steps);
        }
        if !visited.insert(position.clone()) {
            continue;
        }
        let mut nbrs: [ArrayVec<(isize, isize), 12>; 4] = [
            ArrayVec::new(),
            ArrayVec::new(),
            ArrayVec::new(),
            ArrayVec::new(),
        ];
        for i in 0..len {
            let orth = Grid::orthogonal(position[i]);
            for j in 0..4 {
                nbrs[j].push(match grid.get(orth[j]) {
                    None | Some('#') => position[i],
                    _ => orth[j],
                });
            }
        }
        for nbr in nbrs {
            if !visited.contains(&nbr) {
                let dist = heuristic(&nbr);
                frontier.push(Reverse((steps + 1 + dist, steps + 1, nbr)));
            }
        }
    }
    None
}

fn get_optimal_moves2(grid: &Grid) -> usize {
    let mut grid = grid.clone();
    let starting = find_then_empty(&mut grid, '@');
    let targets = find_then_empty(&mut grid, 'S');

    optimal_path2(&grid, &starting, &targets).unwrap()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day10.txt").unwrap();
    let blocks = input
        .lines()
        .batching(|it| {
            let next = it.take_while(|line| !line.is_empty()).collect_vec();
            (!next.is_empty()).then(|| Grid::parse_str(&next.join("\n")))
        })
        .collect_vec();

    let p1: usize = blocks.iter().map(get_optimal_moves).product();
    dbg!(p1);

    let p2 = blocks.iter().map(get_optimal_moves2).product::<usize>();
    dbg!(p2);
}
