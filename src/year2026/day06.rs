//! # Obscured Airfield
//!
//! This problem has a lot of similarities with [Year 2020 Day 20]. We build the grid by first
//! finding any arbitrary corner, which is any light with exactly 2 connections.
//!
//! Then we fill in the top edge, arbitrarily choosing one of the two connected lights, then only
//! choosing lights with 3 or fewer connections. The rest of the grid is then filled in, top to
//! bottom, left to right.
//!
//! Part two asks us to find the position of `2026` relative to 2 basis vectors defined by
//! `(47, 30) -> (29, 59)` and `(47, 30) -> (56, 35)`.
//!
//! Any 2D vector can be expressed as a linear combination of 2 other non-collinear basis vectors:
//! `a * t + b * u`. For the possibly rotated and flipped grid, we know the position of `2026`,
//! so we can find `a` and `b` by solving 2 simultaneous equations. Then multiplying the
//! basis vectors by `a` and `b` will give the answer in the correct reference frame.
//!
//! Define:
//!
//! ```none
//! t = position of "2" - position of "1"
//! u = position of "3" - position of "1"
//! v = position of "2026" - position of "1"
//! ```
//!
//! Then we know that:
//!
//! ```none
//! a * tx + b * ux = vx => [tx ux][a] = [vx] => [a] = [tx ux]⁻¹[vx]
//! a * ty + b * uy = vy    [ty uy][b]   [vy]    [b]   [ty uy]  [vy]
//! ```
//!
//! Solve by finding the inverse of the 2x2 matrix and premultiplying both sides. The inverse is:
//!
//! ```none
//! [a] = __1__ [ uy -ux][vx] = ________1________ [vx * uy - vy * ux]
//! [b]   det A [-ty  tx][vy]   tx * uy - ux * ty [tx * vy - ty * vx]
//! ```
//!
//! The [2D cross product](https://en.wikipedia.org/wiki/Cross_product) `a × b` is
//! `ax * by - ay * bx`, so this simplifies to:
//!
//! ```none
//! [a] = __1__ [v × u]
//! [b]   t × u [t × v]
//! ```
//!
//! [Year 2020 Day 20]: crate::year2020::day20
use crate::util::grid::*;
use crate::util::parse::*;
use crate::util::point::*;

pub fn parse(input: &str) -> Grid<usize> {
    // The lights form a square lattice graph, so each light can have at most 4 neighbors.
    let mut graph = vec![[0; 4]; 2027];
    let mut edges = vec![0; 2027];

    for line in input.lines() {
        let mut iter = line.iter_unsigned::<usize>();
        let from = iter.next().unwrap();

        for to in iter {
            graph[from][edges[from]] = to;
            edges[from] += 1;

            graph[to][edges[to]] = from;
            edges[to] += 1;
        }
    }

    // The grid is square, so its size is the square root of the number of lights.
    let size = edges.iter().filter(|&&count| count > 0).count().isqrt() as i32;
    let mut grid = Grid::new(size, size, 0);
    let mut seen = vec![false; 2027];

    // Find any arbitrary corner.
    let mut light = edges.iter().position(|&count| count == 2).unwrap();
    grid[ORIGIN] = light;
    seen[light] = true;

    // Fill in the top edge.
    for x in 1..size {
        light = *graph[light].iter().find(|&&id| edges[id] <= 3 && !seen[id]).unwrap();
        grid[Point::new(x, 0)] = light;
        seen[light] = true;
    }

    // Fill in the remaining rows.
    for y in 1..size {
        for x in 0..size {
            let point = Point::new(x, y);
            let above = grid[point + UP];
            light = *graph[above].iter().find(|&&id| !seen[id]).unwrap();
            grid[point] = light;
            seen[light] = true;
        }
    }

    grid
}

pub fn part1(grid: &Grid<usize>) -> usize {
    grid[Point::new(grid.width / 2, grid.height / 2)]
}

pub fn part2(grid: &Grid<usize>) -> String {
    // The desired basis vectors are (j - i) and (k - i).
    let [i, j, k] = [Point::new(47, 30), Point::new(29, 59), Point::new(56, 35)];
    // The flipped and rotated basis vectors are t and u.
    let [p, q, r, s] = [1, 2, 3, 2026].map(|id| grid.find(id).unwrap());
    let [t, u, v] = [q, r, s].map(|point| point - p);

    // Invert the matrix and solve for `a` and `b`.
    let cross = |a: Point, b: Point| a.x * b.y - a.y * b.x;
    let determinant = cross(t, u);
    let Point { x, y } = (j - i) * cross(v, u) + (k - i) * cross(t, v);

    format!("{},{}", i.x + x / determinant, i.y + y / determinant)
}
