//! # Word Pass
//!
//! Each step, the password length grows by 1, 2, 3 and so on, which is the
//! [triangular number sequence](https://en.wikipedia.org/wiki/Triangular_number)
//! given by the formula `n * (n + 1) / 2`.
//!
//! We solve by setting up a recurrence relationship. Let `i` be our desired index for a password
//! character. If `i` is greater than the length of the seed then we know that
//! `i = seed + n * (n + 1) / 2` for some `n`. Using the example after step 5 we can figure out
//! the character at index 20 is the same as the character at `5 + n * (n + 1) / 2 = 20` =>
//! `n = 5` => `e`.
//!
//! ```none
//!                    v
//! abcdeacbedccaedebcae
//! 00000000011111111112
//! 12345678901234567890
//! ```
//!
//! Using the [quadratic formula](https://en.wikipedia.org/wiki/Quadratic_formula), this means that
//! `n = (sqrt(1 + 8 * (i - seed)) - 1) / 2`. Each step reduces `i` to approximately `√i`
//! so only about 5 to 6 iterations are needed for each part two character.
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

        // Apply the quadratic formula, rounding up.
        let n = (1 + 8 * i).isqrt().div_ceil(2);
        // Triangular number formula less one, since we rounded up in the previous step.
        let sum = n * (n - 1) / 2;

        // Reduce i by the start of the sequence and reverse.
        i = 2 * (n - 1) - (i - sum);
    }

    seed[i]
}
