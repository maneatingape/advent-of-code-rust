//! # Dusty Shed
//!
//! Using a `HashMap` to count the frequency of elements in a sequence is a classic `O(n)` approach.
//! Since all ids are constrained to 3 digits, a `vec` of size 1,000 will also work instead.
use crate::util::hash::*;
use crate::util::parse::*;

type Input = Vec<(u32, u32)>;

pub fn parse(input: &str) -> Input {
    let mut frequency = FastMap::with_capacity(500);
    input.iter_unsigned().for_each(|id| *frequency.entry(id).or_insert(0) += 1);

    let mut pairs: Vec<_> = frequency.into_iter().collect();
    pairs.sort_unstable_by_key(|&(_, count)| count);
    pairs
}

pub fn part1(input: &Input) -> u32 {
    input.iter().rev().take(3).map(|(id, _)| id).product()
}

pub fn part2(input: &Input) -> u32 {
    input.iter().take(3).map(|(id, _)| id).product()
}
