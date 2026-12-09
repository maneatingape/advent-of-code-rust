//! # Peaceful Parlor
use std::collections::VecDeque;

use crate::util::grid::*;
use crate::util::point::*;

const ANY: u8 = 0b1111110; // .
const WALL: u8 = 1 << 0; // #
const TB: u8 = 1 << 1; // |
const LR: u8 = 1 << 2; // -
const BR: u8 = 1 << 3; // F
const BL: u8 = 1 << 4; // 7
const TR: u8 = 1 << 5; // L
const TL: u8 = 1 << 6; // J

type Input = (i64, i64);

pub fn parse(input: &str) -> Input {
    let mut grid = parse_grid(input);
    let mut todo: Vec<_> = grid.points().filter(|&point| grid[point].count_ones() == 1).collect();

    while let Some(point) = todo.pop() {
        for (&direction, allowed) in ORTHOGONAL.iter().zip(edges_into(grid[point])) {
            let next = point + direction;
            let index = (grid.width * next.y + next.x) as usize;
            if grid.bytes.get(index).is_some_and(|b| b.count_ones() > 1) {
                grid[next] &= allowed;
                if grid[next].count_ones() == 1 {
                    todo.push(next);
                }
            }
        }
    }

    let part_one = print_time(&grid);

    let mut seen = grid.same_size_with(usize::MAX);
    let mut pairs = Vec::new();

    for point in grid.points() {
        if grid[point].count_ones() > 1 || grid[point] == WALL || seen[point] != usize::MAX {
            continue;
        }

        let index = pairs.len();
        let pair @ [first, second] = neighbors(grid[point])
            .map(|direction| follow_trace(&grid, &mut seen, index, point, direction));
        seen[first] = index;
        seen[second] = index;
        pairs.push(pair);
    }

    let mut todo: VecDeque<_> =
        grid.points().filter(|&point| grid[point].count_ones() > 1).collect();

    while let Some(point) = todo.pop_front() {
        if grid[point].count_ones() == 1 {
            // Narrow neighbors
            for (&direction, allowed) in ORTHOGONAL.iter().zip(edges_into(grid[point])) {
                let next = point + direction;
                if grid[next].count_ones() > 1 {
                    grid[next] &= allowed;
                }
            }

            // Connect two pairs
            seen[point] = pairs.len();
            pairs.push([point, point]);

            for next in neighbors(grid[point]).map(|direction| point + direction) {
                if seen[next] != usize::MAX {
                    let start =
                        *pairs[seen[point]].iter().find(|&&other| other != point).unwrap_or(&point);
                    let end = pairs[seen[next]].iter_mut().find(|other| **other == next).unwrap();

                    seen[start] = seen[*end];
                    *end = start;
                }
            }

            continue;
        }

        let left = point;
        let right = point + RIGHT;

        if grid[right].count_ones() > 1 {
            for first in [left + UP, left + LEFT, left + DOWN] {
                for second in [right + UP, right + RIGHT, right + DOWN] {
                    if seen[first] != usize::MAX
                        && seen[second] != usize::MAX
                        && seen[first] == seen[second]
                        && neighbors(grid[first]).contains(&(left - first))
                        && neighbors(grid[second]).contains(&(right - second))
                    {
                        grid[left] &= TB | BL | TL;
                        grid[right] &= TB | BR | TR;
                    }
                }
            }
        }

        let top = point;
        let bottom = point + DOWN;

        if grid[bottom].count_ones() > 1 {
            for first in [top + LEFT, top + UP, top + RIGHT] {
                for second in [bottom + LEFT, bottom + DOWN, bottom + RIGHT] {
                    if seen[first] != usize::MAX
                        && seen[second] != usize::MAX
                        && seen[first] == seen[second]
                        && neighbors(grid[first]).contains(&(top - first))
                        && neighbors(grid[second]).contains(&(bottom - second))
                    {
                        grid[top] &= LR | TR | TL;
                        grid[bottom] &= LR | BR | BL;
                    }
                }
            }
        }

        todo.push_back(point);
    }

    (part_one, print_time(&grid))
}

pub fn part1(input: &Input) -> i64 {
    input.0
}

pub fn part2(input: &Input) -> i64 {
    input.1
}

/// UP, DOWN, LEFT, RIGHT
fn edges_into(trace: u8) -> [u8; 4] {
    match trace {
        WALL => [LR | TR | TL, LR | BL | BR, TB | BL | TL, TB | TR | BR],
        LR => [LR | TR | TL, LR | BL | BR, LR | TR | BR, LR | BL | TL],
        TB => [TB | BL | BR, TB | TR | TL, TB | BL | TL, TB | TR | BR],
        BR => [LR | TR | TL, TB | TR | TL, TB | BL | TL, LR | BL | TL],
        BL => [LR | TR | TL, TB | TR | TL, LR | TR | BR, TB | TR | BR],
        TR => [TB | BL | BR, LR | BL | BR, TB | BL | TL, LR | BL | TL],
        TL => [TB | BL | BR, LR | BL | BR, LR | TR | BR, TB | TR | BR],
        _ => unreachable!(),
    }
}

fn follow_trace(
    grid: &Grid<u8>,
    seen: &mut Grid<usize>,
    index: usize,
    mut point: Point,
    mut direction: Point,
) -> Point {
    seen[point] = index;
    point += direction;

    while grid[point].count_ones() == 1 {
        seen[point] = index;
        direction = match grid[point] {
            TB | LR => direction,
            BL | TR => Point::new(direction.y, direction.x),
            BR | TL => Point::new(-direction.y, -direction.x),
            _ => unreachable!(),
        };
        point += direction;
    }

    point - direction
}

fn neighbors(trace: u8) -> [Point; 2] {
    match trace {
        TB => [UP, DOWN],
        LR => [LEFT, RIGHT],
        BR => [DOWN, RIGHT],
        BL => [DOWN, LEFT],
        TR => [UP, RIGHT],
        TL => [UP, LEFT],
        _ => unreachable!(),
    }
}

fn parse_grid(input: &str) -> Grid<u8> {
    let mut lut = [0; 256];
    lut[b'\n' as usize] = WALL;
    lut[b'#' as usize] = WALL;
    lut[b'.' as usize] = ANY;
    lut[b'|' as usize] = TB;
    lut[b'-' as usize] = LR;
    lut[b'F' as usize] = BR;
    lut[b'7' as usize] = BL;
    lut[b'L' as usize] = TR;
    lut[b'J' as usize] = TL;

    let mut grid = Grid::parse_with_border(input);
    grid.bytes.iter_mut().for_each(|b| *b = lut[*b as usize]);
    grid
}

fn print_time(grid: &Grid<u8>) -> i64 {
    let mut lut = [0; 256];
    lut[TB as usize] = 2;
    lut[LR as usize] = 3;
    lut[BR as usize] = 5;
    lut[BL as usize] = 7;
    lut[TR as usize] = 11;
    lut[TL as usize] = 13;

    grid.points()
        .map(|point| {
            let base = lut[grid[point] as usize];
            let factor = i64::from(1000 * point.x + point.y - 1000);
            factor * base
        })
        .sum()
}
