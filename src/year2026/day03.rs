//! # Foggy Forest
//!
//! First builds a `vec` of trees, then does `O(n²)` pairwise comparisons to find squares. We only
//! ever consider points that are clockwise from our current point, i.e. to the right and on the
//! same row for part one or below for part two.
//!
//! To speed things up, we prune possible comparisons so that only points that form squares that
//! fit into the grid are checked. We build a reverse lookup table that, given a point, returns
//! its index in a dense list of trees. Then we can iterate over ranges without needing any more
//! bounds checks.
//!
//! Finally, since each point is independent, we parallelize the work over multiple threads.
use crate::util::grid::*;
use crate::util::point::*;
use crate::util::thread::*;

type Input = (u32, u32);
type Iter<'a> = ParIter<'a, Point>;

pub fn parse(input: &str) -> Input {
    let grid = Grid::parse(input);
    let mut indices = Grid::new(grid.width + 1, grid.height, 0);
    let mut trees = Vec::with_capacity(2_000);

    // Simultaneously build the list of trees and the reverse lookup table. Storing the trees in
    // a dense contiguous vec enables much faster comparisons than checking a sparse grid.
    for y in 0..grid.height {
        for x in 0..grid.width {
            let point = Point::new(x, y);
            indices[point] = trees.len();

            if grid[point] == b'#' {
                trees.push(point);
            }
        }

        // Making the ranges half-open intervals simplifies the range logic, but requires a sentinel
        // value at the end of each row.
        indices[Point::new(grid.width, y)] = trees.len();
    }

    // Use as many cores as possible to parallelize the search.
    let result = spawn_parallel_iterator(&trees, |iter| worker(&grid, &indices, &trees, iter));
    result.iter().fold((0, 0), |(part_one, part_two), (a, r)| (part_one + a, part_two + a + r))
}

pub fn part1(input: &Input) -> u32 {
    input.0
}

pub fn part2(input: &Input) -> u32 {
    input.1
}

fn worker(grid: &Grid<u8>, indices: &Grid<usize>, trees: &[Point], iter: Iter<'_>) -> (u32, u32) {
    let mut aligned = 0;
    let mut rotated = 0;

    for &first in iter {
        // Axis-aligned squares can only be found on our current row, to the right of our position.
        aligned += row(grid, indices, trees, first, first.y);

        // Rotated squares can be found below our current row. The rotated squares look like:
        //
        //   ←y→
        // ....A..  ↑
        // .......  y
        // ..C...B  ↓
        // .......
        // ....D..
        //
        // Each unit `y` that B is below A pushes the other corner point C to the left,
        // so `y` can't be greater than the amount A is from the left.
        for y in first.y + 1..(first.y + 1 + first.x).min(grid.height) {
            rotated += row(grid, indices, trees, first, y);
        }
    }

    (aligned, rotated)
}

fn row(grid: &Grid<u8>, indices: &Grid<usize>, trees: &[Point], first: Point, y: i32) -> u32 {
    // Corners don't overlap, so squares are at least 2 units in size.
    let from = indices[Point::new(first.x + 1, y)];
    // Restrict the search to squares that we know can possibly fit into the grid. For example:
    //
    // A.B.C
    // .....
    // D.E..
    //
    // A and B can make a square with corners D and E, but the other corners of the square made by
    // A and C will never fit into the grid, so we skip checking it.
    let to = indices[Point::new((first.x + grid.height - y).min(grid.width), y)];

    trees[from..to]
        .iter()
        .map(|&second| {
            // The ASCII value for '#' is odd and '.' is even. Using bitwise logic to convert the
            // result to 0 or 1 is much faster than direct comparisons.
            let edge = (second - first).clockwise();
            u32::from(grid[first + edge] & grid[second + edge] & 1)
        })
        .sum()
}
