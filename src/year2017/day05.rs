//! # A Maze of Twisty Trampolines, All Alike
//!
//! Part one brute forces the jumps. For part two, we can make an observation that the jump offsets
//! will eventually flip-flop between 2 and 3 starting from the beginning, for example:
//!
//! ```none
//! 2 3 2 3 -1
//! ```
//!
//! The twos and threes can be represented in binary compact form, using 0 for 2 and 1 for 3:
//!
//! ```none
//! 0101
//! ```
//!
//! We then precompute all possible combinations for blocks of width 16,
//! using this to accelerate part two.
use std::array::from_fn;

use crate::util::parse::*;

pub fn parse(input: &str) -> Vec<isize> {
    input.iter_signed().collect()
}

/// Brute force implementation.
pub fn part1(input: &[isize]) -> u64 {
    let mut jump = input.to_vec();
    let mut total = 0;
    let mut index = 0;

    while index < jump.len() {
        let next = index.wrapping_add_signed(jump[index]);
        jump[index] += 1;
        total += 1;
        index = next;
    }

    total
}

pub fn part2(input: &[isize]) -> u64 {
    let mut jump = input.to_vec();
    let mut total = 0;
    let mut index = 0;

    let mut fine = 0;
    let mut compact = Vec::new();

    // Precompute all possible combinations for each binary starting number from 0 to 2¹⁶,
    // starting at any offset from 0..2.
    let cache: Vec<[_; 0x10000]> =
        Vec::from_fn(3, |offset| from_fn(|value| compute_block(value, offset)));

    while index < jump.len() {
        if index / 16 < compact.len() {
            if index % 16 >= 3 {
                let j = index / 16;
                let (next, steps, delta) = compute_block(compact[j], index % 16);

                compact[j] = usize::from(next);
                total += u64::from(steps);
                index += usize::from(delta);
            }

            // Index lies within precomputed blocks.
            for value in &mut compact[index / 16..] {
                let (next, steps, delta) = cache[index % 16][*value];

                *value = usize::from(next);
                total += u64::from(steps);
                index += usize::from(delta);
            }
        } else {
            // Fall back to part one approach.
            let next = index.wrapping_add_signed(jump[index]);
            jump[index] += if jump[index] == 3 { -1 } else { 1 };
            total += 1;

            // The frontier of twos and threes advances through the jump offsets. Offsets that
            // are already two or three in the input count too, even if they are never visited
            // again. Each time it crosses a block of 16 add to the compact binary representation.
            while fine < jump.len() && (jump[fine] == 2 || jump[fine] == 3) {
                fine += 1;
                if fine.is_multiple_of(16) {
                    let value =
                        (fine - 16..fine).rev().fold(0, |acc, i| (acc << 1) | (jump[i] & 1));
                    compact.push(value as usize);
                }
            }

            index = next;
        }
    }

    total
}

#[inline]
fn compute_block(mut value: usize, mut offset: usize) -> (u16, u8, u8) {
    let start = offset;
    let mut steps = 0;

    while offset < 16 {
        value ^= 1 << offset;
        steps += 1;
        offset += 3 - ((value >> offset) & 1);
    }

    (value as u16, steps, (offset - start) as u8)
}
