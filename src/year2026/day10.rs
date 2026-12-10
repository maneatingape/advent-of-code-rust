//! # Icy Expanse
use std::array::from_fn;
use std::collections::VecDeque;

use crate::util::grid::*;
use crate::util::hash::*;
use crate::util::point::*;

const ROBOTS: usize = 12;
const BUCKETS: usize = 32; // At least 2 * ROBOTS + 1

type Input = Vec<(Vec<Point>, Vec<Point>, Grid<usize>)>;

pub fn parse(input: &str) -> Input {
    input
        .split("\n\n")
        .map(|chunk| {
            let grid = Grid::parse(chunk);
            let mut todo = VecDeque::new();
            let mut cost = grid.same_size_with(usize::MAX);

            let find = |needle: u8| grid.points().filter(|&point| grid[point] == needle).collect();
            let starts: Vec<_> = find(b'@');
            let ends: Vec<_> = find(b'S');

            for &end in &ends {
                todo.push_back((end, 0));
                cost[end] = 0;
            }

            while let Some((point, steps)) = todo.pop_front() {
                for next in ORTHOGONAL.map(|o| point + o) {
                    if grid[next] != b'#' && cost[next] == usize::MAX {
                        todo.push_back((next, steps + 1));
                        cost[next] = steps + 1;
                    }
                }
            }

            (starts, ends, cost)
        })
        .collect()
}

pub fn part1(input: &Input) -> usize {
    input
        .iter()
        .map(|(starts, _, cost)| starts.iter().map(|&start| cost[start]).sum::<usize>())
        .product()
}

pub fn part2(input: &Input) -> usize {
    input.iter().map(|(starts, ends, cost)| astar(starts, ends, cost)).product()
}

fn astar(starts: &[Point], ends: &[Point], cost: &Grid<usize>) -> usize {
    let to_index = |point: Point| (cost.width * point.y + point.x) as u16;
    let mut up = vec![0; cost.bytes.len()];
    let mut down = vec![0; cost.bytes.len()];
    let mut left = vec![0; cost.bytes.len()];
    let mut right = vec![0; cost.bytes.len()];

    for point in cost.points() {
        if cost[point] < usize::MAX {
            let from = to_index(point);

            for (direction, array) in
                [(UP, &mut up), (DOWN, &mut down), (LEFT, &mut left), (RIGHT, &mut right)]
            {
                let next = point + direction;
                array[from as usize] = if cost[next] < usize::MAX { to_index(next) } else { from };
            }
        }
    }

    let size = starts.len();
    let mut points = [0; ROBOTS];
    let mut finish = [0; ROBOTS];

    for i in 0..size {
        points[i] = to_index(starts[i]);
        finish[i] = to_index(ends[i]);
    }

    let mut i = 0;
    let mut todo: [_; BUCKETS] = from_fn(|_| Vec::with_capacity(1_000));
    let mut best = FastMap::with_capacity(200_000);

    todo[0].push((points, 0));
    best.insert(points, 0);

    loop {
        while let Some((points, steps)) = todo[i % BUCKETS].pop() {
            if points == finish {
                return steps;
            }

            for array in [&up, &down, &left, &right] {
                let mut next = points;
                let mut heuristic = 0;

                for point in &mut next[..size] {
                    *point = array[*point as usize];
                    heuristic = heuristic.max(cost.bytes[*point as usize]);
                }

                let next_steps = steps + 1;

                if best.get(&next).is_none_or(|&c| next_steps < c) {
                    todo[(heuristic + next_steps) % BUCKETS].push((next, next_steps));
                    best.insert(next, next_steps);
                }
            }
        }

        i += 1;
    }
}
