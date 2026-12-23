//! # Icy Expanse
//!
//! Our high-level approach is an [A*](https://en.wikipedia.org/wiki/A*_search_algorithm) search.
//! This [fantastic blog](https://www.redblobgames.com/pathfinding/a-star/introduction.html)
//! is a great introduction to this algorithm. The trick to good performance is the correct choice
//! of heuristic. The heuristic must be [admissible](https://en.wikipedia.org/wiki/Admissible_heuristic)
//! and ideally as close to the real distance as possible.
//!
//! Some options considered but not chosen are:
//! * Sum of the Manhattan distances of all robots. This is simple, but the shortest path to the
//!   exit may move up or to the left, which makes it so weak as to have little benefit.
//! * Maximum distance of any robot to the exit. This can be computed by first doing a one-off
//!   BFS from the exit and marking the distance at every point. This is an improvement over the
//!   previous heuristic.
//!
//! The best heuristic choice is the maximum
//! [shortest common supersequence](https://en.wikipedia.org/wiki/Shortest_common_supersequence)
//! computed over every distinct pair of robots. This never overestimates, gives a much tighter
//! bound and reduces the states explored by a factor of ten. We only need the length of the SCS,
//! which for strings `x` and `y` is `|x| + |y| - |LCS|`. LCS is the
//! [longest common subsequence](https://en.wikipedia.org/wiki/Longest_common_subsequence) and
//! can be computed using a dynamic programming approach.
//!
//! To solve efficiently, we also use a few other techniques:
//! * All grids are independent, so they can be solved in parallel with multithreading. With only
//!   5 grids, the slowest grid dominates the time.
//! * The grid with 2 robots only explores a portion of the larger maze, so we can compute the LCS
//!   lazily.
//! * The `astar` method is generic over the number of robots to reduce the size of the `robots`
//!   array to the minimum needed.
//! * Distance plus heuristic increases by at most 2 per step per robot, so a fixed-length
//!   [bucket queue](https://en.wikipedia.org/wiki/Bucket_queue) will work and is much faster than
//!   a generic min heap.
use std::array::from_fn;
use std::collections::VecDeque;

use crate::util::grid::*;
use crate::util::hash::*;
use crate::util::point::*;
use crate::util::thread::*;

type Input = (Vec<u64>, Vec<u64>);

#[derive(Default)]
struct Cell {
    distance: u16,      // Distance to the shelter.
    parent: usize,      // Parent index starting from 0 at the shelter.
    instruction: usize, // Direction moved from the parent to reach this cell.
    moves: [u16; 4],    // Index of the next cell in each direction.
}

/// Computes the length of the shortest common supersequence of the instructions for any pair of
/// regions.
struct Scs {
    width: usize,
    table: Vec<u16>,
}

impl Scs {
    fn new(x: &[Cell], y: &[Cell]) -> Self {
        Self { width: x.len(), table: vec![0; x.len() * y.len()] }
    }

    /// Compute SCS lazily using zero as a sentinel value.
    #[inline]
    fn get(&mut self, x: &[Cell], y: &[Cell], i: usize, j: usize) -> u16 {
        let index = i + j * self.width;
        if self.table[index] == 0 {
            self.table[index] = self.compute(x, y, i, j);
        }
        self.table[index]
    }

    /// The `cold` attribute tells the compiler to optimize on the assumption that this function
    /// will be called rarely.
    #[cold]
    fn compute(&mut self, x: &[Cell], y: &[Cell], i: usize, j: usize) -> u16 {
        if i == 0 || j == 0 {
            // SCS of a string with the empty string is just itself.
            x[i].distance + y[j].distance
        } else if x[i].instruction == y[j].instruction {
            // First property `LCS(X^A, Y^A) = LCS(X, Y)^A`.
            1 + self.get(x, y, x[i].parent, y[j].parent)
        } else {
            // Second property `LCS(X^A, Y^B) = Max(LCS(X^A, Y), LCS(X, Y^B))`.
            1 + self.get(x, y, x[i].parent, j).min(self.get(x, y, i, y[j].parent))
        }
    }
}

/// Solve each maze independently in parallel.
pub fn parse(input: &str) -> Input {
    let blocks: Vec<_> = input.split("\n\n").collect();
    spawn_parallel_iterator(&blocks, worker).into_iter().flatten().collect()
}

pub fn part1(input: &Input) -> u64 {
    input.0.iter().product()
}

pub fn part2(input: &Input) -> u64 {
    input.1.iter().product()
}

/// Making `astar` generic over the number of robots speeds things up by reducing the state needed
/// to the minimum.
fn worker(iter: ParIter<'_, &str>) -> Vec<(u64, u64)> {
    iter.map(|&block| match block.matches('@').count() {
        2 => astar::<2, 4>(block),
        3 => astar::<3, 6>(block),
        4 => astar::<4, 8>(block),
        5 => astar::<5, 10>(block),
        12 => astar::<12, 24>(block),
        _ => unreachable!(),
    })
    .collect()
}

fn astar<const ROBOTS: usize, const BUCKETS: usize>(block: &str) -> (u64, u64) {
    let grid = Grid::parse(block);
    let find = |needle: u8| grid.points().filter(|&point| grid[point] == needle).collect();
    let starts: Vec<_> = find(b'@');
    let ends: Vec<_> = find(b'S');

    // Build the SCS for every pair of robots.
    let mut indices = grid.same_size_with(usize::MAX);
    let regions: Vec<_> = ends.iter().map(|&end| explore(&grid, &mut indices, end)).collect();
    let mut pairs: Vec<_> = (0..ROBOTS)
        .flat_map(|i| (i + 1..ROBOTS).map(move |j| (i, j)))
        .map(|(i, j)| (i, j, Scs::new(&regions[i], &regions[j])))
        .collect();

    // The heuristic is the maximum length of any SCS.
    let mut heuristic = |robots: &[u16; ROBOTS]| {
        pairs
            .iter_mut()
            .map(|(i, j, scs)| {
                scs.get(&regions[*i], &regions[*j], robots[*i] as usize, robots[*j] as usize)
            })
            .max()
            .unwrap()
    };

    // The part one answer is the sum of the initial distances.
    let robots: [_; ROBOTS] = from_fn(|i| indices[starts[i]] as u16);
    let part_one = regions
        .iter()
        .zip(robots)
        .map(|(region, cell)| region[cell as usize].distance as u64)
        .sum();

    // Use a faster bucket queue instead of a generic min heap priority queue.
    let first = heuristic(&robots) as usize;
    let mut todo: [_; BUCKETS] = from_fn(|_| Vec::with_capacity(1_000));
    todo[first % BUCKETS].push((robots, 0));

    // Combine the positions of all robots into a single unique integer that is faster to hash.
    let size = regions.iter().map(Vec::len).max().unwrap();
    let key = |robots: &[u16]| robots.iter().fold(0, |key, &cell| key * size + cell as usize);

    let mut cost = FastMap::with_capacity(20_000);
    cost.insert(key(&robots), 0);

    for bucket in first.. {
        while let Some((robots, steps)) = todo[bucket % BUCKETS].pop() {
            // The end is always the first cell in each region.
            if robots == [0; ROBOTS] {
                return (part_one, steps as u64);
            }

            let steps = steps + 1;
            let moves: [_; ROBOTS] = from_fn(|i| regions[i][robots[i] as usize].moves);

            for direction in 0..4 {
                let next = moves.map(|cells| cells[direction]);
                let previous = cost.entry(key(&next)).or_insert(u16::MAX);
                if steps < *previous {
                    *previous = steps;
                    let bucket = (heuristic(&next) + steps) as usize;
                    todo[bucket % BUCKETS].push((next, steps));
                }
            }
        }
    }

    unreachable!()
}

/// BFS from the end, numbering cells in the order that they are found. For example:
///
/// ```none
/// #######    ##################
/// #@#...#    #  9  # 12 13 14 #
/// #.#.#.#    #  7  # 11  # 15 #
/// #...#.#    #  6  8 10  # 16 #
/// #.#####    #  5  ############
/// #....S#    #  4  3  2  1  0 #
/// #######    ##################
/// ```
///
/// The shelter is always cell 0 and each parent has a lower index than its children. For example,
/// cell 6 has a distance of 6, its parent is cell 5 and its moves, in the order up, down, left and
/// right, are `[7, 5, 6, 8]`. Moving left is blocked by a wall, so the robot stays in cell 6.
fn explore(grid: &Grid<u8>, indices: &mut Grid<usize>, end: Point) -> Vec<Cell> {
    let mut region = vec![Cell::default()];
    let mut todo = VecDeque::from([end]);
    indices[end] = 0;

    while let Some(point) = todo.pop_front() {
        let parent = indices[point];

        for (instruction, next) in ORTHOGONAL.map(|o| point + o).into_iter().enumerate() {
            if grid[next] != b'#' {
                if indices[next] == usize::MAX {
                    let index = region.len();
                    indices[next] = index;

                    let distance = region[parent].distance + 1;
                    region.push(Cell { distance, parent, instruction, moves: [index as u16; 4] });

                    todo.push_back(next);
                }

                // Robots stay in place if their next move is blocked.
                region[parent].moves[instruction] = indices[next] as u16;
            }
        }
    }

    region
}
