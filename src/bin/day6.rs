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

    //Hashmap of ids to array backed vector of connected ids. Sparse representation.
    let edges = get_edges(&input);

    //corners have exactly 2 edges
    let corners: Option<[isize; 4]> = edges
        .0
        .iter()
        .filter_map(|(&id, v)| (v.len() == 2).then_some(id))
        .collect_array();

    // if we don't have 4 corners, something has already gone wrong with the input
    let corners = corners.expect("There should be exactly 4 corners");

    // each element of this vec is the distance from corner of index i to every id
    let corner_dist = corners
        .iter()
        .map(|c| distances_to(&edges, *c))
        .collect_vec();

    // midpoint is simply the unique point that has the same distance to all corners
    let midpoint = edges
        .0
        .keys()
        .find(|key| corner_dist.iter().map(|cdist| cdist[key]).all_equal())
        .expect("Graph has no midpoint");

    println!("p1: {midpoint:?}");

    let coords = [(1, [47isize, 30]), (2, [29, 59]), (3, [56, 35])];

    //topleft is at x,y. Distance to 1 is 47 - x + 30 - y. Distance to 2 is 29 - x + 59 - y. Distance to 3 is 56 - x + 35 - y
    // d1, d2 and d3 has been calculated for all corners. We can find x + y for which these equations hold.

    // first we do d2 - d1, d3 - d2, d1 - d3, and find which corner is the topleft
    let topleft_index = (0..4)
        .find(|&c| {
            coords.iter().circular_array_windows::<2>().all(
                |[&(id1, [x1, y1]), &(id2, [x2, y2])]| {
                    x2 - x1 + y2 - y1 == corner_dist[c][&id2] - corner_dist[c][&id1]
                },
            )
        })
        .unwrap();

    //topright is at x+w,y. Distance to 1 is x+w-47, 30 -y, etc. We can get x + w - y from subtracting these equations.
    // d2 - d1 =
    let topright_index = (0..4)
        .find(|&c| {
            coords.iter().circular_array_windows::<2>().all(
                |[&(id1, [x1, y1]), &(id2, [x2, y2])]| {
                    x1 - x2 + y2 - y1 == corner_dist[c][&id2] - corner_dist[c][&id1]
                },
            )
        })
        .unwrap();

    let get_dist_from_corner = |corner_index: usize, id: isize| corner_dist[corner_index][&id];

    // 1 is at 47, 30, which is x + dx, y + dy. dx + dy is known (d1) sp we can work out x + y by doing
    // 47 + 30 = x + dx + y + dy = x + y + d1 thus x + y = 47 + 30 - d1
    let x_plus_y =
        (coords[0].1[0] + coords[0].1[1]) - get_dist_from_corner(topleft_index, coords[0].0);

    // 1 is at 47, 30. The topright corner is at a,b. The distance from topright to 1 is da,db, and da+db=d1 is known.
    // Then, 47,30 = (a - da,b + db) and 47 - 30 = a - da - (b + db) = a - b - d1. Thus, a - b = d1 + (47 - 30).
    // Now realise that topright has coordinates (x + w, y), so a=x + w and b=y. Thus, x + w - y = d1 + 47 - 30.
    let x_sub_y_plus_w =
        get_dist_from_corner(topright_index, coords[0].0) + coords[0].1[0] - coords[0].1[1];

    //w is simply distance from top left to top right
    let w = get_dist_from_corner(topleft_index, corners[topright_index]);

    //grid origin is at:
    let (grid_x, grid_y) = (
        (x_plus_y + x_sub_y_plus_w - w) / 2,
        (x_plus_y + w - x_sub_y_plus_w) / 2,
    );

    let get_coords = |id| {
        // = x + y
        let topleft_dist = corner_dist[topleft_index][&id];

        //
        let topright_dist = corner_dist[topright_index][&id];

        let dy = (topleft_dist + topright_dist - w) / 2;
        let dx = (topleft_dist + w - topright_dist) / 2;

        [grid_x + dx, grid_y + dy]
    };

    //sanity check. If our coords are right, we should be able to work out the coords
    for (id, coords) in coords {
        assert_eq!(get_coords(id), coords);
    }
    let p2 = get_coords(2026);
    println!("p2: {p2:?}");
}
