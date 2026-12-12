//! # Unfathomable Workshop
use std::array::from_fn;
use std::collections::VecDeque;

use crate::util::grid::*;
use crate::util::iter::*;
use crate::util::point::*;

const ROOMS: usize = 62;

pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u64 {
    let mut exists = [false; ROOMS];
    let mut recursive = vec![Grid::new(0, 0, 0); ROOMS];
    let mut mundane = vec![Grid::new(0, 0, 0); ROOMS];

    for block in input.split("\n\n\n") {
        let [first, second, third] = block.split("\n\n").chunk::<3>().next().unwrap();

        let index = to_index(first.as_bytes()[6]);
        exists[index] = true;

        let Grid { width, height, bytes } = Grid::parse(second);
        recursive[index] = Grid { width, height, bytes: bytes.into_iter().map(to_index).collect() };

        mundane[index] = Grid::parse(third);
    }

    let size = mundane[to_index(b'T')].width;
    // Same order as ORTHOGONAL
    let entrances = [
        Point::new(size / 2, 0),        // UP
        Point::new(size / 2, size - 1), // DOWN
        Point::new(0, size / 2),        // LEFT
        Point::new(size - 1, size / 2), // RIGHT
    ];
    let mut nested = vec![[[[u64::MAX; 4]; 4]; ROOMS]; 10];
    let mut seen = Grid::new(size, size, [u64::MAX; 4]);

    for room in 0..ROOMS {
        if exists[room] {
            for (from, &start) in entrances[..3].iter().enumerate() {
                let seen = bfs(&mundane[room], start);
                nested[0][room][from] = entrances.map(|point| seen[point]);
            }
            // Distances are symmetric so the last row is the transpose of the last column.
            nested[0][room][3] = from_fn(|edge| nested[0][room][edge][3]);
        }
    }

    for depth in 1..10 {
        for room in 0..ROOMS {
            if exists[room] {
                for (from, &start) in entrances[..3].iter().enumerate() {
                    bfs_weighted(&recursive[room], &nested[depth - 1], &mut seen, (start, from));
                    nested[depth][room][from] = from_fn(|edge| seen[entrances[edge]][edge]);
                }
                // Distances are symmetric so the last row is the transpose of the last column.
                nested[depth][room][3] = from_fn(|edge| nested[depth][room][edge][3]);
            }
        }
    }

    nested[9][to_index(b'T')][2][3] // LEFT to RIGHT
}

pub fn part2(_input: &str) -> &'static str {
    "n/a"
}

fn bfs(grid: &Grid<u8>, start: Point) -> Grid<u64> {
    let mut todo = VecDeque::new();
    let mut seen = grid.same_size_with(u64::MAX);

    todo.push_back((start, 0));
    seen[start] = 0;

    while let Some((point, steps)) = todo.pop_front() {
        for next in ORTHOGONAL.map(|o| point + o) {
            if grid.contains(next) && grid[next] == b'.' && steps + 1 < seen[next] {
                todo.push_back((next, steps + 1));
                seen[next] = steps + 1;
            }
        }
    }

    seen
}

fn bfs_weighted(
    grid: &Grid<usize>,
    nested: &[[[u64; 4]; 4]],
    seen: &mut Grid<[u64; 4]>,
    (start, edge): (Point, usize),
) {
    let mut todo = VecDeque::with_capacity(1000);
    todo.push_back((start, edge, 0));

    seen.bytes.fill([u64::MAX; 4]);
    seen[start][edge] = 0;

    while let Some((point, from, cost)) = todo.pop_front() {
        for to in 0..4 {
            if from == to {
                // Neighboring room
                let next = point + ORTHOGONAL[from];
                if !grid.contains(next) {
                    continue;
                }

                let to = from ^ 1; // Change edge, e.g. from BOTTOM to TOP
                let next_cost = cost + 1;

                if next_cost < seen[next][to] {
                    todo.push_back((next, to, next_cost));
                    seen[next][to] = next_cost;
                }
            } else {
                // Move within room
                let extra = nested[grid[point]][from][to];
                let next_cost = cost.saturating_add(extra);

                if next_cost < seen[point][to] {
                    todo.push_back((point, to, next_cost));
                    seen[point][to] = next_cost;
                }
            }
        }
    }
}

fn to_index(room: u8) -> usize {
    if room.is_ascii_uppercase() {
        usize::from(room - b'A')
    } else if room.is_ascii_lowercase() {
        usize::from(room - b'a' + 26)
    } else {
        usize::from(room - b'0' + 52)
    }
}
