//! # Foggy Forest
use crate::util::grid::*;

type Input = (u32, u32);

pub fn parse(input: &str) -> Input {
    let grid = Grid::parse(input);
    let tree = |point| grid.contains(point) && grid[point] == b'#';
    let trees: Vec<_> = grid.points().filter(|&point| grid[point] == b'#').collect();

    let mut part_one = 0;
    let mut part_two = 0;

    for (i, &first) in trees.iter().enumerate() {
        for &second in &trees[i + 1..] {
            if first.x < second.x {
                let orthogonal = (second - first).clockwise();
                let square = tree(first + orthogonal) && tree(second + orthogonal);

                part_one += u32::from(square && first.y == second.y);
                part_two += u32::from(square);
            }
        }
    }

    (part_one, part_two)
}

pub fn part1(input: &Input) -> u32 {
    input.0
}

pub fn part2(input: &Input) -> u32 {
    input.1
}
