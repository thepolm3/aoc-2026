use std::collections::{HashMap, HashSet};

use arrayvec::ArrayVec;
use itertools::Itertools;

#[derive(Debug, Clone)]
struct GridGraph(HashMap<isize, ArrayVec<isize, 4>>);
//use array vec since each node has at most 4 edges
fn get_edges(input: &str) -> GridGraph {
    let mut edges: GridGraph = GridGraph(HashMap::new());

    for line in input.lines() {
        let (id, connections) = line.split_once('-').unwrap();
        for id2 in connections.split(',') {
            edges
                .0
                .entry(id.parse().unwrap())
                .or_default()
                .push(id2.parse().unwrap());
            edges
                .0
                .entry(id2.parse().unwrap())
                .or_default()
                .push(id.parse().unwrap());
        }
    }
    edges
}

fn distances_to<'a>(graph: &GridGraph, node: isize) -> HashMap<isize, isize> {
    let mut result = HashMap::new();

    let mut frontier = HashSet::from([node]);
    for dist in 0.. {
        let mut next_frontier = HashSet::new();
        for x in &frontier {
            if result.contains_key(x) || next_frontier.contains(x) {
                continue;
            }
            result.insert(*x, dist);
            next_frontier.extend(graph.0[x].iter());
        }
        if next_frontier.is_empty() {
            return result;
        }
        frontier = next_frontier;
    }
    unreachable!();
}

fn main() {
    let input = std::fs::read_to_string("inputs/day6.txt").unwrap();

    let edges = get_edges(&input);

    let corners = edges
        .0
        .iter()
        .filter_map(|(&id, v)| (v.len() == 2).then_some(id))
        .collect_vec();
    assert_eq!(corners.len(), 4);

    let dists = corners
        .iter()
        .map(|c| distances_to(&edges, *c))
        .collect_vec();

    let midpoint = edges
        .0
        .keys()
        .map(|key| (key, dists.iter().map(|cdist| cdist[key]).min()))
        .max_by_key(|(_, b)| *b);

    dbg!(midpoint);

    let coords = [(1, [47isize, 30]), (2, [29, 59]), (3, [56, 35])];

    //topleft is at x,y. Distance to 1 is 47 - x + 30 - y. Distance to 2 is 29 - x + 59 - y. Distance to 3 is 56 - x + 35 - y
    // d1, d2 and d3 can be calculated for all corners. We can find x + y for which these equations hold.
    // so we do d2 - d1, d3 - d2, d1 - d3, and find where this equals what we expect.
    let topleft = (0..4)
        .find(|&c| {
            coords.iter().circular_array_windows::<2>().all(
                |[&(id1, [x1, y1]), &(id2, [x2, y2])]| {
                    x2 - x1 + y2 - y1 == dists[c][&id2] - dists[c][&id1]
                },
            )
        })
        .unwrap();
    //topright is at x+w,y. Distance to 1 is x+w-47, 30 -y, etc. We can get x + w - y from subtracting these equations.
    // d2 - d1 =
    let topright = (0..4)
        .find(|&c| {
            coords.iter().circular_array_windows::<2>().all(
                |[&(id1, [x1, y1]), &(id2, [x2, y2])]| {
                    x1 - x2 + y2 - y1 == dists[c][&id2] - dists[c][&id1]
                },
            )
        })
        .unwrap();

    let x_plus_y = (coords[0].1[1] + coords[0].1[0]) - dists[topleft][&coords[0].0];
    let x_sub_y_plus_w = dists[topright][&coords[0].0] - (coords[0].1[1] - coords[0].1[0]);
    let w = dists[topleft][&corners[topright]];

    let (grid_x, grid_y) = (
        (x_plus_y + x_sub_y_plus_w - w) / 2,
        (x_plus_y + w - x_sub_y_plus_w) / 2,
    );

    let get_coords = |id| {
        // = x + y
        let topleft_dist = dists[topleft][&id];

        //
        let topright_dist = dists[topright][&id];

        let dy = (topleft_dist + topright_dist - w) / 2;
        let dx = (topleft_dist + w - topright_dist) / 2;

        [grid_x + dx, grid_y + dy]
    };

    //sanity check. If our coords are right, we should be able to work out the coords
    for (id, coords) in coords {
        assert_eq!(get_coords(id), coords);
    }
    let p2 = get_coords(2026);
    dbg!(p2);
}
