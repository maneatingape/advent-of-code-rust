//! # Perilous Pier
//!
//! Brute force approach that tries all combinations of sequences from length `1` to `n - 1`.
//! For each sequence of length `k`, we check that all colors at offsets `0, k, 2k...` are either
//! the same or `?`. Then we do the same for `1, k + 1, 2k + 1...` and so on, until the entire
//! sequence has been checked. Rust iterators handle this neatly in a stateless way.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    input.as_bytes().split(|&b| b == b'\n').map(instructions).sum()
}

pub fn part2(input: &str) -> usize {
    instructions(&input.bytes().filter(|&b| b != b'\n').collect::<Vec<_>>())
}

fn instructions(barcode: &[u8]) -> usize {
    (1..barcode.len()).find(|&size| repeat(barcode, size)).unwrap_or(barcode.len())
}

fn repeat(barcode: &[u8], size: usize) -> bool {
    (0..size).all(|i| {
        let mut colors = barcode[i..].iter().step_by(size).filter(|&&c| c != b'?');
        colors.next().is_none_or(|first| colors.all(|color| color == first))
    })
}
