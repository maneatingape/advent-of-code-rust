//! # Icy Expanse
use std::collections::VecDeque;

use crate::util::grid::*;
use crate::util::hash::*;
use crate::util::heap::*;
use crate::util::point::*;

type Input = Vec<(Vec<Point>, Vec<Point>, Grid<u64>)>;

pub fn parse(input: &str) -> Input {
    input
        .split("\n\n")
        .map(|chunk| {
            let grid = Grid::parse(chunk);
            let mut todo = VecDeque::new();
            let mut cost = grid.same_size_with(u64::MAX);

            let find = |needle: u8| grid.points().filter(|&point| grid[point] == needle).collect();
            let starts: Vec<_> = find(b'@');
            let ends: Vec<_> = find(b'S');

            for &end in &ends {
                todo.push_back((end, 0));
                cost[end] = 0;
            }

            while let Some((point, steps)) = todo.pop_front() {
                for next in ORTHOGONAL.map(|o| point + o) {
                    if grid[next] != b'#' && cost[next] == u64::MAX {
                        todo.push_back((next, steps + 1));
                        cost[next] = steps + 1;
                    }
                }
            }

            (starts, ends, cost)
        })
        .collect()
}

pub fn part1(input: &Input) -> u64 {
    input
        .iter()
        .map(|(starts, _, cost)| starts.iter().map(|&start| cost[start]).sum::<u64>())
        .product()
}

pub fn part2(input: &Input) -> u64 {
    input
        .iter()
        .map(|(starts, ends, cost)| {
            let mut todo = MinHeap::new();
            let mut best = FastMap::new();

            todo.push(0, (starts.clone(), 0));
            best.insert(starts.clone(), 0);

            while let Some((_, (points, steps))) = todo.pop() {
                if points == *ends {
                    return steps;
                }
                if steps > best[&points] {
                    continue;
                }

                for direction in ORTHOGONAL {
                    let next: Vec<_> = points
                        .iter()
                        .map(|&point| {
                            let next = point + direction;
                            if cost[next] == u64::MAX { point } else { next }
                        })
                        .collect();

                    let next_steps = steps + 1;
                    let heuristic = next.iter().map(|&point| cost[point]).max().unwrap();

                    if best.get(&next).is_none_or(|&c| next_steps < c) {
                        todo.push(heuristic + next_steps, (next.clone(), next_steps));
                        best.insert(next, next_steps);
                    }
                }
            }

            unreachable!()
        })
        .product()
}
