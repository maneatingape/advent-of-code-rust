//! # One-Time Pad
//!
//! Brute force slog through all possible keys, parallelized as much as possible.
//! To speed up part one each digit has its own mutex to reduce contention between threads.
//! An optimization for part two is a quick method to convert `u32` to 8 ASCII digits.
use std::collections::BTreeSet;
use std::fmt::NumBuffer;
use std::sync::Mutex;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering::Relaxed;

use self::implementation::*;
use crate::util::bitset::*;
use crate::util::md5::*;
use crate::util::thread::*;

/// Atomics can be safely shared between threads.
struct Shared {
    input: String,
    part_two: bool,
    iter: AtomicIter,
    limit: AtomicU32,
    digits: [Mutex<Digit>; 16],
    found: Mutex<BTreeSet<u32>>,
}

/// Indices of the hashes that contain a sequence of 3 or 5 of the same digit.
#[derive(Default)]
struct Digit {
    threes: BTreeSet<u32>,
    fives: BTreeSet<u32>,
}

pub fn parse(input: &str) -> &str {
    input.trim()
}

/// Hash each key once.
pub fn part1(input: &str) -> u32 {
    generate_pad(input, false)
}

/// Hash each key an additional 2016 times.
pub fn part2(input: &str) -> u32 {
    generate_pad(input, true)
}

/// Find the first 64 keys that satisfy the rules.
fn generate_pad(input: &str, part_two: bool) -> u32 {
    let step = if cfg!(feature = "simd") { 32 } else { 1 };
    let shared = Shared {
        input: input.to_owned(),
        part_two,
        iter: AtomicIter::new(0, step),
        limit: AtomicU32::new(u32::MAX),
        digits: Default::default(),
        found: Mutex::default(),
    };

    // Use as many cores as possible to parallelize the search.
    spawn(|| worker(&shared));

    let found = shared.found.into_inner().unwrap();
    found.into_iter().nth(63).unwrap()
}

/// Write the salt and integer index as ASCII characters.
fn format_string(prefix: &str, n: u32) -> ([u32; 16], usize) {
    let mut number = NumBuffer::new();
    let digits = n.format_into(&mut number).as_bytes();
    let size = prefix.len() + digits.len();

    let mut block = [0; 16];
    for (i, &byte) in prefix.as_bytes().iter().chain(digits).enumerate() {
        block[i / 4] |= u32::from(byte) << (8 * (i % 4));
    }

    (block, size)
}

/// Match sequences of 3 and 5 digits, each given as a bitmask of digits.
fn update(shared: &Shared, n: u32, three: u32, five: u32) {
    // Compare against all 5 digit sequences.
    for digit in three.biterator() {
        let Digit { threes, fives } = &mut *shared.digits[digit].lock().unwrap();
        threes.insert(n);

        if fives.range(n + 1..n + 1001).next().is_some() {
            add_keys(shared, [n]);
        }
    }

    // Compare against all 3 digit sequences.
    for digit in five.biterator() {
        let Digit { threes, fives } = &mut *shared.digits[digit].lock().unwrap();
        fives.insert(n);

        add_keys(shared, threes.range(n.saturating_sub(1000)..n).copied());
    }
}

/// A smaller key can still be confirmed by a later five, so once we have at least 64 keys keep
/// going until 1000 hashes after the current 64th key.
fn add_keys(shared: &Shared, keys: impl IntoIterator<Item = u32>) {
    let mut found = shared.found.lock().unwrap();
    found.extend(keys);

    if let Some(key) = found.iter().nth(63) {
        shared.limit.store(key + 1000, Relaxed);
    }
}

#[cfg(not(feature = "simd"))]
mod implementation {
    use super::*;

    pub(super) fn worker(shared: &Shared) {
        while let Some(n) = shared.iter.next()
            && n <= shared.limit.load(Relaxed)
        {
            // Calculate the hash.
            let (mut block, size) = format_string(&shared.input, n);
            let mut result = hash_fixed(&mut block, size);

            if shared.part_two {
                let mut block = [0; 16];

                for _ in 0..2016 {
                    for (i, word) in result.into_iter().enumerate() {
                        [block[2 * i], block[2 * i + 1]] = to_ascii(word);
                    }
                    result = hash_fixed(&mut block, 32);
                }
            }

            check(shared, n, result);
        }
    }

    /// Quickly convert a `u32` to 8 ASCII values, split into 2 little-endian words.
    #[inline]
    fn to_ascii(n: u32) -> [u32; 2] {
        // Spread each nibble into its own byte, for example `1234abcd` becomes `010203040a0b0c0d`.
        let n = u64::from(n);
        let n = (n | (n << 16)) & 0x0000ffff0000ffff;
        let n = (n | (n << 8)) & 0x00ff00ff00ff00ff;
        let n = (n | (n << 4)) & 0x0f0f0f0f0f0f0f0f;

        // If a digit is 0 to 9 then we need to add `0x30` to convert to an ASCII digit.
        // For digits from 10 to 15 we need to further add `0x27` to convert to lowercase ASCII.
        // Steps:
        // * Add 6 to each digit
        // * If digit is 10 or higher then the highest bit in each nibble will be set
        // * Shift this bit to create a mask
        // * Multiply mask by 0x27 to get ASCII conversion offset
        // For example, mask of `010203040a0b0c0d` is `0000000001010101`.
        let mask = ((n + 0x0606060606060606) >> 4) & 0x0101010101010101;
        let ascii = (n + 0x3030303030303030 + 0x27 * mask).swap_bytes();
        [ascii as u32, (ascii >> 32) as u32]
    }

    /// Check for sequences of 3 or 5 consecutive matching digits.
    fn check(shared: &Shared, n: u32, [a, b, c, d]: [u32; 4]) {
        let mut prev = u32::MAX;
        let mut same = 1;
        let mut three = 0;
        let mut five = 0;

        for mut word in [d, c, b, a] {
            for _ in 0..8 {
                let next = word & 0xf;

                same = if next == prev { same + 1 } else { 1 };

                if same == 3 {
                    three = 1 << next;
                }
                if same == 5 {
                    five |= 1 << next;
                }

                word >>= 4;
                prev = next;
            }
        }

        update(shared, n, three, five);
    }
}

#[cfg(feature = "simd")]
mod implementation {
    use std::simd::prelude::*;

    use super::*;

    type Vector = Simd<u32, 32>;

    /// Use SIMD to compute hashes in parallel in blocks of 32.
    pub(super) fn worker(shared: &Shared) {
        let mut result = [Vector::splat(0); 4];

        while let Some(start) = shared.iter.next()
            && start <= shared.limit.load(Relaxed)
        {
            // Calculate the hash.
            for i in 0..32 {
                let (mut block, size) = format_string(&shared.input, start + i as u32);

                for (lanes, word) in result.iter_mut().zip(hash_fixed(&mut block, size)) {
                    lanes[i] = word;
                }
            }

            if shared.part_two {
                // The 32 hex digits are followed by the padding bit and the length in bits.
                let mut words = [Simd::splat(0); 16];

                for _ in 0..2016 {
                    for i in 0..4 {
                        words[2 * i] = to_ascii(result[i] >> 16);
                        words[2 * i + 1] = to_ascii(result[i] & Simd::splat(0xffff));
                    }
                    result = hash_fixed(&mut words, 32);
                }
            }

            check(shared, start, &result);
        }
    }

    /// Convert 16 bits to the 4 ASCII hex digits that the next hash reads as a little endian
    /// word, using the same steps as the scalar `to_ascii` in every lane.
    #[inline]
    fn to_ascii(n: Vector) -> Vector {
        // Spread each nibble into its own byte, most significant nibble first in memory.
        let n = (n | (n << 8)) & Simd::splat(0x00ff00ff);
        let n = (n | (n << 4)) & Simd::splat(0x0f0f0f0f);
        let n = n.swap_bytes();

        let mask = ((n + Simd::splat(0x06060606)) >> 4) & Simd::splat(0x01010101);
        n + Simd::splat(0x30303030) + Simd::splat(0x27) * mask
    }

    /// Check for sequences of 3 or 5 consecutive matching digits.
    #[inline]
    fn check(shared: &Shared, start: u32, &[a, b, c, d]: &[Vector; 4]) {
        let mut prev = Vector::splat(u32::MAX);
        let mut same = Vector::splat(1);
        let mut three = Vector::splat(0);
        let mut five = Vector::splat(0);

        for mut word in [d, c, b, a] {
            for _ in 0..8 {
                let next = word & Simd::splat(0xf);
                let bit = Simd::splat(1) << next;

                same = next.simd_eq(prev).select(same + Simd::splat(1), Simd::splat(1));
                three = same.simd_eq(Simd::splat(3)).select(bit, three);
                five |= same.simd_eq(Simd::splat(5)).select(bit, Simd::splat(0));

                word >>= 4;
                prev = next;
            }
        }

        let mask = (three | five).simd_ne(Simd::splat(0)).to_bitmask();

        for i in mask.biterator() {
            update(shared, start + i as u32, three[i], five[i]);
        }
    }
}
