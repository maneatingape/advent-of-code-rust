//! # Explosives in Cyberspace
//!
//! The only difference between part one and two is that we recursively decompress inner sequences.
use crate::util::parse::*;

pub fn parse(input: &str) -> &[u8] {
    input.trim().as_bytes()
}

pub fn part1(input: &[u8]) -> usize {
    decompress(input, false)
}

pub fn part2(input: &[u8]) -> usize {
    decompress(input, true)
}

fn decompress(mut slice: &[u8], part_two: bool) -> usize {
    let mut length = 0;

    // Find the next marker.
    while let Some((plain, marker)) = slice.split_once(|&b| b == b'(') {
        let (next, amount) = number(marker);
        let (next, repeat) = number(next);
        let (data, rest) = next.split_at(amount);

        // For part two, recursively decompress data.
        let result = if part_two { decompress(data, true) } else { amount };

        slice = rest;
        length += plain.len() + result * repeat;
    }

    // Add remaining plain data that doesn't contain any marker.
    length + slice.len()
}

fn number(slice: &[u8]) -> (&[u8], usize) {
    // Skip over trailing delimiter.
    let (digits, rest) = slice.split_once(|b| !b.is_ascii_digit()).unwrap();
    let n = digits.iter().fold(0, |n, &b| 10 * n + b.to_decimal::<usize>());
    (rest, n)
}
