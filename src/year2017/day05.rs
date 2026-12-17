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
//!
//! Crossing a block starts at offset 0, 1 or 2, and the starting offset of each block depends on
//! the previous block. To keep this chain short the results for all three offsets are packed
//! into a single table entry, so that the address of the lookup depends only on the block
//! and the offset just selects the bits.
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
    // starting at any offset from 0..2. Each offset uses 16 bits of `cache` for the next value
    // of the block and 4 bits for the offset in the following block (multiplied by 4 so that it
    // is already the shift for the next lookup). A block takes from 5 to 8 steps,
    // stored in 2 bits per offset in `count`.
    let mut count = vec![0; 0x10000];
    let cache: Vec<_> = (0..0x10000)
        .map(|value| {
            (0..3).fold(0, |acc, offset| {
                let (next, steps, delta) = compute_block(value, offset);
                let after = u64::from(delta) + offset as u64 - 16;

                count[value] |= (steps - 5) << (2 * offset);
                acc | (u64::from(next) << (16 * offset)) | ((4 * after) << (48 + 4 * offset))
            })
        })
        .collect();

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
            let start = index / 16;
            let mut shift = 4 * (index % 16);

            for value in &mut compact[start..] {
                let packed: u64 = cache[*value];
                let steps: u8 = count[*value];

                *value = (packed >> (4 * shift)) as u16 as usize;
                total += 5 + u64::from((steps >> (shift / 2)) & 3);
                shift = ((packed >> 48) >> shift) as usize & 15;
            }

            index = 16 * compact.len() + shift / 4;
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
