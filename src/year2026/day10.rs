//! # Icy Expanse
use std::array::from_fn;
use std::collections::VecDeque;

use crate::util::grid::*;
use crate::util::hash::*;
use crate::util::point::*;
use crate::util::thread::*;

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
    spawn_parallel_iterator(input, |iter| {
        iter.map(|(starts, ends, cost)| {
            if starts.len() == 2 {
                astar_two(starts, ends, cost)
            } else {
                astar(starts, ends, cost)
            }
        })
        .product::<usize>()
    })
    .iter()
    .product()
}

fn astar(starts: &[Point], ends: &[Point], cost: &Grid<usize>) -> usize {
    let to_index = |point: Point| (cost.width * point.y + point.x) as u16;
    let mut moves: [_; 4] = from_fn(|_| vec![0; cost.bytes.len()]);

    for point in cost.points() {
        if cost[point] < usize::MAX {
            for (&direction, slice) in ORTHOGONAL.iter().zip(&mut moves) {
                let from = to_index(point);
                let to = point + direction;
                slice[from as usize] = if cost[to] < usize::MAX { to_index(to) } else { from };
            }
        }
    }

    let size = starts.len();
    let mut robots = [0; ROBOTS];
    let mut finish = [0; ROBOTS];

    for i in 0..size {
        robots[i] = to_index(starts[i]);
        finish[i] = to_index(ends[i]);
    }

    let mut todo: [_; BUCKETS] = from_fn(|_| Vec::with_capacity(1_000));
    let mut best = FastMap::with_capacity(200_000);

    todo[0].push((robots, 0));
    best.insert(robots, 0);

    for bucket in 0.. {
        while let Some((robots, steps)) = todo[bucket % BUCKETS].pop() {
            if robots == finish {
                return steps;
            }

            for direction in &moves {
                let next_steps = steps + 1;
                let mut next = robots;
                let mut heuristic = 0;

                for point in &mut next[..size] {
                    *point = direction[*point as usize];
                    heuristic = heuristic.max(cost.bytes[*point as usize]);
                }

                if best.get(&next).is_none_or(|&c| next_steps < c) {
                    todo[(heuristic + next_steps) % BUCKETS].push((next, next_steps));
                    best.insert(next, next_steps);
                }
            }
        }
    }

    unreachable!()
}

fn astar_two(starts: &[Point], ends: &[Point], cost: &Grid<usize>) -> usize {
    let to_index = |point: Point| (cost.width * point.y + point.x) as u16;
    let mut moves: [_; 4] = from_fn(|_| vec![0; cost.bytes.len()]);

    // Number the interior cells of each sub-maze from 0..n
    let stride = (cost.width - 1) / 2;
    let width = stride - 1;
    let n = (width * (cost.height - 2)) as usize;
    let mut cell = vec![0; cost.bytes.len()];

    for point in cost.points() {
        if cost[point] < usize::MAX {
            let from = to_index(point);
            cell[from as usize] = (width * (point.y - 1) + (point.x - 1) % stride) as usize;

            for (&direction, array) in ORTHOGONAL.iter().zip(&mut moves) {
                let next = point + direction;
                array[from as usize] = if cost[next] < usize::MAX { to_index(next) } else { from };
            }
        }
    }

    let robots = [to_index(starts[0]), to_index(starts[1])];
    let finish = [to_index(ends[0]), to_index(ends[1])];
    let key = |[a, b]: [u16; 2]| cell[a as usize] + n * cell[b as usize];

    let mut todo: [_; BUCKETS] = from_fn(|_| Vec::with_capacity(1_000));
    let mut best = vec![u16::MAX; n * n];

    todo[0].push((robots, 0));
    best[key(robots)] = 0;

    for bucket in 0.. {
        while let Some((robots, steps)) = todo[bucket % BUCKETS].pop() {
            if robots == finish {
                return steps;
            }

            for direction in &moves {
                let next_steps = steps + 1;
                let next = robots.map(|point| direction[point as usize]);
                let heuristic = cost.bytes[next[0] as usize].max(cost.bytes[next[1] as usize]);

                if next_steps < best[key(next)] as usize {
                    todo[(heuristic + next_steps) % BUCKETS].push((next, next_steps));
                    best[key(next)] = next_steps as u16;
                }
            }
        }
    }

    unreachable!()
}
