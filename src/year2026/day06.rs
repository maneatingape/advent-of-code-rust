//! # Obscured Airfield
use crate::util::grid::*;
use crate::util::parse::*;
use crate::util::point::*;

pub fn parse(input: &str) -> Grid<usize> {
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

    let mut grid = Grid::new(41, 41, 0);
    let mut seen = vec![false; 2027];

    // Find any arbitrary corner.
    let mut light = edges.iter().position(|&count| count == 2).unwrap();
    grid[ORIGIN] = light;
    seen[light] = true;

    // Fill in the top edge.
    for x in 1..41 {
        light = *graph[light].iter().find(|&&light| edges[light] <= 3 && !seen[light]).unwrap();
        grid[Point::new(x, 0)] = light;
        seen[light] = true;
    }

    // Fill in remaining rows.
    for y in 1..41 {
        for x in 0..41 {
            let point = Point::new(x, y);
            let above = grid[point + UP];
            light = *graph[above].iter().find(|&&light| !seen[light]).unwrap();
            grid[point] = light;
            seen[light] = true;
        }
    }

    grid
}

pub fn part1(grid: &Grid<usize>) -> usize {
    grid[Point::new(20, 20)]
}

pub fn part2(grid: &Grid<usize>) -> String {
    let one = Point::new(47, 30);
    let two = Point::new(29, 59) - one;
    let three = Point::new(56, 35) - one;

    let origin = grid.find(1).unwrap();
    let us = forward(grid.find(2).unwrap() - origin);
    let vs = forward(grid.find(3).unwrap() - origin);
    let ws = forward(grid.find(2026).unwrap() - origin);

    for i in 0..8 {
        let u = us[i];
        let v = vs[i];

        if u == two && v == three {
            let w = one + ws[i];
            return format!("{},{}", w.x, w.y);
        }
    }

    unreachable!()
}

/// O = Original
/// H = Flip horizontal
/// V = Flip vertical
/// R = Rotate clockwise 90 degrees
/// Sequence: [O, H, V, HV, R, RH, RV, RHV]
fn forward(point: Point) -> [Point; 8] {
    let Point { x, y } = point;
    [
        Point::new(x, y),
        Point::new(-x, y),
        Point::new(x, -y),
        Point::new(-x, -y),
        Point::new(-y, x),
        Point::new(y, x),
        Point::new(-y, -x),
        Point::new(y, -x),
    ]
}
