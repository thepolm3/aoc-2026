use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque},
};

use aoc_2026::grid::Grid;
use arrayvec::ArrayVec;
use itertools::Itertools;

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

fn optimal_path(grid: &Grid, start: (isize, isize), end: (isize, isize)) -> Option<usize> {
    let mut visited = HashSet::new();

    let mut frontier = HashSet::from([start]);
    let mut new_frontier = HashSet::new();
    for d in 0.. {
        // println!("{d}\n{frontier:?}\n{new_frontier:?}\n{grid}");
        if frontier.is_empty() {
            return None;
        }
        if frontier.contains(&end) {
            return Some(d);
        }

        for pos in frontier.drain() {
            visited.insert(pos);
            new_frontier.extend(
                Grid::orthogonal(pos)
                    .into_iter()
                    .filter(|nbr| grid.get(*nbr).is_some_and(|x| x == &'.'))
                    .filter(|nbr| !visited.contains(nbr)),
            );
        }
        std::mem::swap(&mut frontier, &mut new_frontier);
    }
    None
}

fn get_optimal_moves(grid: &Grid) -> usize {
    let mut grid = grid.clone();
    let starting = find_then_empty(&mut grid, '@');
    let targets = find_then_empty(&mut grid, 'S');

    (0..starting.len())
        .filter_map(|i| optimal_path(&grid, starting[i], targets[i]))
        .sum()
}

fn distance_from(grid: &Grid, end: (isize, isize)) -> HashMap<(isize, isize), usize> {
    grid.positions()
        .filter(|pos| grid.get(*pos) == Some(&'.'))
        .filter_map(|pos| optimal_path(grid, pos, end).map(|opt| (pos, opt)))
        .collect()
}

fn optimal_path2(
    grid: &Grid,
    start: ArrayVec<(isize, isize), 12>,
    end: ArrayVec<(isize, isize), 12>,
) -> Option<usize> {
    let mut visited = HashSet::new();
    let len = start.len();
    let tables: Vec<_> = end.iter().map(|&e| distance_from(grid, e)).collect();
    let h = |s: &[(isize, isize)]| {
        s.iter()
            .zip(&tables)
            .map(|(p, t)| t.get(p).copied().unwrap_or(usize::MAX / 2))
            .max()
            .unwrap()
    };

    let d = h(&start);
    let mut frontier = BinaryHeap::from([Reverse((d, 0, start))]);
    while let Some(Reverse((d, steps, position))) = frontier.pop() {
        // println!("{position:?}");
        if position == end {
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
                let dist = h(&nbr);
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
    println!("starting next one");
    optimal_path2(&grid, starting, targets).unwrap()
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
