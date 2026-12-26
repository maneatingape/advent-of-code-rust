//! # Sprawling Warehouse
//!
//! One approach to solving part two is to work through the input backwards, starting with a single
//! range from 2026 to 2026. When we encounter an instruction like `acc = acc + 2000 if acc < 460`,
//! we calculate the overlap, then split the range into two, since there are now two numbers that
//! could map to 2026. To stop an exponential explosion, it's crucial to merge ranges after each
//! step, so that the number of ranges stays manageable. My input produced roughly 100,000 ranges
//! by the last instruction.
//!
//! A much faster approach uses a forward pass through the instructions that grows linearly.
//! We store tuples of `(number, delta)` that partition the number line, starting with
//! positive and negative infinity:
//!
//! ```none
//! -∞.......∞
//! +1       -1
//! ```
//!
//! For the instruction `acc = acc + 48 if acc < 460`, we then "fold" the number line on itself:
//!
//! ```none
//! -∞...460...508....∞
//! +1   +1    -1    -1
//! ```
//!
//! For every fold, we take the prefix sum at `y`, which is the sum of all numbers less than it. In
//! this example, we add two extra deltas, which are the prefix sum at 460 and its negative at 508.
//! This means that the length of the list of numbers starts at 2 and grows linearly by at most 2
//! for each instruction. `sub` instructions flip both the position and sign of the
//! delta. For example, `acc = 2109 - acc if acc > 1055` would flip `(2000, +1)` to `(110, -1)`.
//!
//! The answer to part two is the prefix sum at position 2026 after processing all instructions.
use crate::util::parse::*;

#[derive(Clone, Copy)]
pub enum Instruction {
    Add(i64),
    AddLessThan(i64, i64),
    AddGreaterThan(i64, i64),
    Sub(i64),
    SubLessThan(i64, i64),
    SubGreaterThan(i64, i64),
}

pub fn parse(input: &str) -> Vec<Instruction> {
    let mut tokens = Vec::new();
    input
        .lines()
        .map(|line| {
            // Reuse tokens vec to minimize allocations.
            tokens.clear();
            tokens.extend(line.split_ascii_whitespace());

            match tokens[2..] {
                [_, "+", x] => Instruction::Add(x.signed()),
                [_, "+", x, .., "<", y] => Instruction::AddLessThan(x.signed(), y.signed()),
                [_, "+", x, .., ">", y] => Instruction::AddGreaterThan(x.signed(), y.signed()),
                [x, "-", _] => Instruction::Sub(x.signed()),
                [x, "-", .., "<", y] => Instruction::SubLessThan(x.signed(), y.signed()),
                [x, "-", .., ">", y] => Instruction::SubGreaterThan(x.signed(), y.signed()),
                _ => unreachable!(),
            }
        })
        .collect()
}

/// Forward pass through the instructions with a single value.
pub fn part1(input: &[Instruction]) -> i64 {
    input.iter().fold(2026, |acc, &instruction| match instruction {
        Instruction::Add(x) => acc + x,
        Instruction::AddLessThan(x, y) if acc < y => acc + x,
        Instruction::AddGreaterThan(x, y) if acc > y => acc + x,
        Instruction::Sub(x) => x - acc,
        Instruction::SubLessThan(x, y) if acc < y => x - acc,
        Instruction::SubGreaterThan(x, y) if acc > y => x - acc,
        _ => acc,
    })
}

pub fn part2(input: &[Instruction]) -> i64 {
    let min = i64::MIN;
    let max = i64::MAX;
    let infinity = 1 << 62;

    // Start with a single value covering negative to positive infinity.
    let mut deltas = vec![(-infinity, 1), (infinity, -1)];

    for &instruction in input {
        // Find the number ranges that each instruction affects, plus potential new numbers.
        let (x, add, sub, new) = match instruction {
            Instruction::Add(x) => (x, min..max, 0..0, vec![]),
            Instruction::AddLessThan(x, y) => {
                let sum = prefix_sum(&deltas, y - 1);
                (x, min..y, 0..0, vec![(y, sum), (y + x, -sum)])
            }
            Instruction::AddGreaterThan(x, y) => {
                let sum = prefix_sum(&deltas, y);
                (x, y + 1..max, 0..0, vec![(y + 1, -sum), (y + 1 + x, sum)])
            }
            Instruction::Sub(x) => (x, 0..0, min..max, vec![]),
            Instruction::SubLessThan(x, y) => {
                let sum = prefix_sum(&deltas, y - 1);
                (x, 0..0, min..y, vec![(y, sum), (x - y + 1, sum)])
            }
            Instruction::SubGreaterThan(x, y) => {
                let sum = prefix_sum(&deltas, y);
                (x, 0..0, y + 1..max, vec![(y + 1, -sum), (x - y, -sum)])
            }
        };

        // `add` moves values, while `sub` reflects values and also flips the signs of the deltas.
        for (k, v) in &mut deltas {
            if add.contains(k) {
                *k += x;
            } else if sub.contains(k) {
                *k = x + 1 - *k;
                *v = -*v;
            }
        }

        // Conditional instructions add 2 extra values to the number line.
        deltas.extend(new);
    }

    prefix_sum(&deltas, 2026)
}

/// Calculate the sum of all deltas, up to and including the target key.
fn prefix_sum(deltas: &[(i64, i64)], target: i64) -> i64 {
    deltas.iter().filter_map(|&(k, v)| (k <= target).then_some(v)).sum()
}
