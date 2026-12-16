//! # Unfathomable Workshop
use std::array::from_fn;

use crate::util::grid::*;
use crate::util::iter::*;
use crate::util::point::*;

type Input = (usize, Vec<Grid<u8>>, Vec<Grid<usize>>);
type Room = [[u64; 4]; 4];

pub fn parse(input: &str) -> Input {
    let mut to_index = [0; 256];
    let (recursive, mundane): (Vec<_>, Vec<_>) = input
        .split("\n\n\n")
        .enumerate()
        .map(|(i, block)| {
            let [first, second, third] = block.split("\n\n").chunk::<3>().next().unwrap();

            let room = first.as_bytes()[6];
            to_index[room as usize] = i;

            (Grid::parse(second), Grid::parse(third))
        })
        .collect();

    let workshop = to_index['T' as usize];
    let recursive = recursive
        .into_iter()
        .map(|Grid { width, height, bytes }| {
            let bytes = bytes.into_iter().map(|b| to_index[b as usize]).collect();
            Grid { width, height, bytes }
        })
        .collect();

    (workshop, mundane, recursive)
}

pub fn part1(input: &Input) -> u64 {
    let (workshop, mundane, recursive) = input;
    let size = mundane[*workshop].width;
    // Same order as ORTHOGONAL, which is UP, DOWN, LEFT, RIGHT.
    let entrances = [
        Point::new(size / 2, 0),
        Point::new(size / 2, size - 1),
        Point::new(0, size / 2),
        Point::new(size - 1, size / 2),
    ];

    let mut nested = vec![Room::default(); recursive.len()];
    let mut expand = nested.clone();

    for depth in 0..9 {
        for room in 0..recursive.len() {
            for (from, &start) in entrances[..3].iter().enumerate() {
                let cost = &mut expand[room][from];
                *cost = [u64::MAX; 4];

                if depth == 0 {
                    dfs_mundane(&mundane[room], cost, start, from, 0);
                } else {
                    dfs_recursive(&nested, &recursive[room], cost, start, from, 0);
                }
            }
            // Distances are symmetric, so the last row is the transpose of the last column.
            expand[room][3] = from_fn(|edge| expand[room][edge][3]);
        }

        (nested, expand) = (expand, nested);
    }

    // Only room "T" needs to be computed at the highest level, from LEFT to RIGHT.
    let mut cost = [u64::MAX; 4];
    dfs_recursive(&nested, &recursive[*workshop], &mut cost, entrances[2], 2, 0);
    cost[3]
}

pub fn part2(_input: &Input) -> &'static str {
    "n/a"
}

/// Paths within a room are trees with no cycles, so there is exactly one route to each exit,
/// and never moving back through the edge we came from is enough to avoid revisiting points.
fn dfs_mundane(grid: &Grid<u8>, cost: &mut [u64; 4], point: Point, from: usize, steps: u64) {
    for to in 0..4 {
        if to != from {
            // Neighboring room
            let next = point + ORTHOGONAL[to];

            if !grid.contains(next) {
                // We've reached an entrance.
                cost[to] = steps;
            } else if grid[next] == b'.' {
                // Neighboring room. Change edge, e.g. from BOTTOM to TOP, and include the extra
                // step from room to room.
                dfs_mundane(grid, cost, next, to ^ 1, steps + 1);
            }
        }
    }
}

fn dfs_recursive(
    nested: &[Room],
    grid: &Grid<usize>,
    cost: &mut [u64; 4],
    point: Point,
    from: usize,
    steps: u64,
) {
    for to in 0..4 {
        let extra = nested[grid[point]][from][to];

        if to != from && extra != u64::MAX {
            let next = point + ORTHOGONAL[to];

            if grid.contains(next) {
                // Neighboring room. Change edge, e.g. from BOTTOM to TOP, and include the extra
                // step from room to room.
                dfs_recursive(nested, grid, cost, next, to ^ 1, steps + extra + 1);
            } else {
                // Move within room.
                cost[to] = steps + extra;
            }
        }
    }
}
