//! # Word Pass
use crate::util::parse::*;

type Input = (Vec<char>, usize, usize);

pub fn parse(input: &str) -> Input {
    let tokens: Vec<_> = input.split_ascii_whitespace().collect();
    let seed = tokens[1].chars().collect();
    let start = tokens[4].unsigned();
    let length = tokens[7].unsigned();
    (seed, start, length)
}

pub fn part1(input: &Input) -> String {
    password(input, 0)
}

pub fn part2(input: &Input) -> String {
    password(input, 100_000_000_000_000)
}

fn password(input: &Input, offset: usize) -> String {
    let (seed, start, length) = input;
    let from = start + offset - 1;
    let to = from + length;
    (from..to).map(|i| letter(seed, i)).collect()
}

fn letter(seed: &[char], mut i: usize) -> char {
    let size = seed.len();

    while i >= size {
        i -= size;

        let n = (1 + 8 * i).isqrt().div_ceil(2);
        let sum = n * (n - 1) / 2;

        i = 2 * (n - 1) - (i - sum);
    }

    seed[i]
}
