//! # Unfathomable Workshop
//!
//! We make three observations about the structure of the input that simplify the solution:
//!
//! * Both mundane and recursive rooms only have 4 entrances in the center of the top, left, right
//!   and bottom edges.
//! * Paths within a room form a [tree](https://en.wikipedia.org/wiki/Tree_(abstract_data_type)).
//!   There are no cycles, so there is exactly one route between each pair of entrances.
//!   A depth-first search will find the cheapest path between entrances so Dijkstra is not needed.
//! * Higher levels quickly converge to the same path through each room, so we can prune dead ends
//!   from the search to speed things up. Higher levels never add connections between the edges of
//!   each room, meaning that dead ends only accumulate.
use std::array::from_fn;

use crate::util::grid::*;
use crate::util::iter::*;
use crate::util::point::*;

type Room = [[u64; 4]; 4];

pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u64 {
    let mut rooms: Vec<_> = input
        .split("\n\n\n")
        .map(|block| {
            let [first, second, third] = block.split("\n\n").chunk::<3>().next().unwrap();
            (first.as_bytes()[6], Grid::parse(second), Grid::parse(third))
        })
        .collect();

    // Entrances are at the middle of each edge.
    let half = rooms[0].1.width / 2;
    let center = Point::new(half, half);
    let entrances = ORTHOGONAL.map(|offset| center + offset * half);

    // We only need the previous level when computing the next.
    let mut nested = vec![Room::default(); 128];
    let mut expand = vec![Room::default(); 128];

    for depth in 0..10 {
        // Only room "T" needs to be entered at the highest level.
        for (letter, recursive, mundane) in
            rooms.iter_mut().filter(|(letter, ..)| depth < 9 || *letter == b'T')
        {
            let grid = if depth == 0 { mundane } else { recursive };
            let mut room = [[u64::MAX; 4]; 4];

            // Distances are symmetric, so searching from 3 entrances is enough.
            for (from, &start) in entrances[..3].iter().enumerate() {
                dfs(&nested, grid, &mut room[from], start, from, 0);
            }

            // Distances are symmetric, so the last row is the transpose of the last column.
            room[3] = from_fn(|edge| room[edge][3]);
            expand[*letter as usize] = room;
        }

        (nested, expand) = (expand, nested);
    }

    // Room "T" from left to right.
    nested[b'T' as usize][2][3]
}

pub fn part2(_input: &str) -> &'static str {
    "n/a"
}

/// Depth-first search from an entrance to all possible other entrances. Skipping moves back
/// through the edge we came from is enough to avoid revisiting points. Returns `true` if any
/// entrance can be reached from this point. Otherwise, the room is a dead end and is marked as a
/// wall `#` so that subsequent searches never visit it again.
fn dfs(
    nested: &[Room],
    grid: &mut Grid<u8>,
    cost: &mut [u64; 4],
    point: Point,
    from: usize,
    steps: u64,
) -> bool {
    nested[grid[point] as usize][from]
        .into_iter()
        .enumerate()
        .filter(|&(to, extra)| to != from && extra != u64::MAX)
        .fold(false, |found, (to, extra)| {
            let next = point + ORTHOGONAL[to];
            let next_steps = steps + extra;

            if !grid.contains(next) {
                // We've reached an entrance.
                cost[to] = next_steps;
                true
            } else if grid[next] == b'#' {
                // Skip dead ends.
                found
            } else if dfs(nested, grid, cost, next, to ^ 1, next_steps + 1) {
                // Neighboring room. Change edge, for example from BOTTOM to TOP,
                // then include the extra step between rooms.
                true
            } else {
                // We've hit a dead end. Mark as a wall so that we don't visit again.
                grid[next] = b'#';
                found
            }
        })
}
