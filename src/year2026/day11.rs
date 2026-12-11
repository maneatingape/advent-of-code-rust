//! # Sprawling Warehouse
use std::ops::Range;

use crate::util::parse::*;

pub struct Instruction {
    x: i64,
    negate: bool,
    range: Range<i64>,
}

impl Instruction {
    fn apply(&self, acc: i64) -> i64 {
        if !self.range.contains(&acc) {
            acc
        } else if self.negate {
            self.x - acc
        } else {
            acc + self.x
        }
    }
}

pub fn parse(input: &str) -> Vec<Instruction> {
    input
        .lines()
        .map(|line| {
            let tokens: Vec<_> = line.split_ascii_whitespace().collect();

            let (x, negate) = match tokens[2..5] {
                [_, "+", x] => (x.signed(), false),
                [x, "-", _] => (x.signed(), true),
                _ => unreachable!(),
            };
            let range = match tokens[5..] {
                [] => i64::MIN..i64::MAX,
                [.., "<", y] => i64::MIN..y.signed(),
                [.., ">", y] => y.signed::<i64>() + 1..i64::MAX,
                _ => unreachable!(),
            };

            Instruction { x, negate, range }
        })
        .collect()
}

pub fn part1(input: &[Instruction]) -> i64 {
    input.iter().fold(2026, |acc, rule| rule.apply(acc))
}

pub fn part2(input: &[Instruction]) -> i64 {
    let target = 2026..2027;
    let mut current = vec![target];
    let mut next = Vec::new();

    for rule in input.iter().rev() {
        let mut push = |range: Range<i64>| {
            if !range.is_empty() {
                next.push(range);
            }
        };

        for Range { start, end } in current.drain(..) {
            // No overlap.
            push(start..end.min(rule.range.start));
            push(start.max(rule.range.end)..end);

            // Overlap.
            let (from, to) = if rule.negate {
                (rule.x - end + 1, rule.x - start + 1)
            } else {
                (start - rule.x, end - rule.x)
            };
            push(from.max(rule.range.start)..to.min(rule.range.end));
        }

        // Merge overlapping or *adjacent* ranges.
        next.sort_unstable_by_key(|range| range.start);
        next.dedup_by(|next, range| {
            if next.start <= range.end {
                range.end = range.end.max(next.end);
                true
            } else {
                false
            }
        });

        (current, next) = (next, current);
    }

    current.iter().map(|range| range.end - range.start).sum()
}
