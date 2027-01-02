//! # The Ideal Stocking Stuffer
//!
//! This solution relies on brute forcing combinations as quickly as possible using an internal
//! implementation of the [`MD5`] hashing algorithm.
//!
//! Each number's hash is independent of the others, so we speed things up by using threading
//! to search in parallel in blocks of 1000 numbers at a time.
//!
//! Using the [`format!`] macro to join the secret key to the number is quite slow. To go faster
//! we reuse the same block of `u32` words, updating only the last three digits.
//! The numbers from 1 to 999 are handled specially.
//!
//! Interestingly, the total time to solve this problem is *extremely* sensitive to the secret key
//! provided as input. For example, my key required ~10⁷ iterations to find the answer to part two.
//! However, for unit testing, I was able to randomly find a value that takes only 455 iterations,
//! about 22,000 times faster!
//!
//! [`MD5`]: crate::util::md5
//! [`format!`]: std::format
use std::fmt::NumBuffer;
use std::sync::atomic::{AtomicU32, Ordering};

use self::implementation::*;
use crate::util::md5::*;
use crate::util::thread::*;

pub struct Shared {
    prefix: String,
    iter: AtomicIter,
    first: AtomicU32,
    second: AtomicU32,
}

pub fn parse(input: &str) -> Shared {
    let shared = Shared {
        prefix: input.trim().to_owned(),
        iter: AtomicIter::new(1000, 1000),
        first: AtomicU32::new(u32::MAX),
        second: AtomicU32::new(u32::MAX),
    };

    // Handle the first 999 numbers specially as the number of digits varies.
    for n in 1..1000 {
        let (mut block, size) = format_string(&shared.prefix, n);
        check_hash(&mut block, size, n, &shared);
    }

    // Use as many cores as possible to parallelize the remaining search.
    spawn(|| worker(&shared));
    shared
}

pub fn part1(input: &Shared) -> u32 {
    input.first.load(Ordering::Relaxed)
}

pub fn part2(input: &Shared) -> u32 {
    input.second.load(Ordering::Relaxed)
}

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

fn check_hash(block: &mut [u32; 16], size: usize, n: u32, shared: &Shared) {
    let [result, ..] = hash_fixed(block, size);

    if result & 0xffffff00 == 0 {
        shared.second.fetch_min(n, Ordering::Relaxed);
        shared.iter.stop();
    } else if result & 0xfffff000 == 0 {
        shared.first.fetch_min(n, Ordering::Relaxed);
    }
}

#[cfg(not(feature = "simd"))]
mod implementation {
    use super::*;

    pub(super) fn worker(shared: &Shared) {
        while let Some(offset) = shared.iter.next() {
            let (prefix, size) = format_string(&shared.prefix, offset);

            for n in 0..1000 {
                let mut block = prefix;

                // Format macro is very slow, so update digits directly. The last three digits of
                // the prefix are always ASCII zero `0x30`, so bitwise OR is the same as addition.
                for (i, digit) in [n / 100, (n / 10) % 10, n % 10].into_iter().enumerate() {
                    let index = size - 3 + i;
                    block[index / 4] |= digit << (8 * (index % 4));
                }

                check_hash(&mut block, size, offset + n, shared);
            }
        }
    }
}

#[cfg(feature = "simd")]
mod implementation {
    use std::array::from_fn;
    use std::simd::prelude::*;

    use super::*;
    use crate::util::bitset::*;

    pub(super) fn worker(shared: &Shared) {
        while let Some(start) = shared.iter.next() {
            let (prefix, size) = format_string(&shared.prefix, start);
            let block = &mut prefix.map(Simd::<u32, 32>::splat);

            for offset in (0..992).step_by(32) {
                check_hash_simd(block, prefix, size, start, offset, shared);
            }

            let block = &mut prefix.map(Simd::<u32, 8>::splat);
            check_hash_simd(block, prefix, size, start, 992, shared);
        }
    }

    fn check_hash_simd<const N: usize>(
        block: &mut [Simd<u32, N>; 16],
        prefix: [u32; 16],
        size: usize,
        start: u32,
        offset: u32,
        shared: &Shared,
    ) {
        // Restore the words that contain the last three digits. The other words stay the same.
        for index in [(size - 3) / 4, (size - 1) / 4] {
            block[index] = Simd::splat(prefix[index]);
        }

        // Format macro is very slow, so update digits directly. The last three digits of the
        // prefix are always ASCII zero `0x30`, so bitwise OR is the same as addition.
        let n: [u32; N] = from_fn(|i| offset + i as u32);
        let digits = [n.map(|n| n / 100), n.map(|n| (n / 10) % 10), n.map(|n| n % 10)];

        for (i, digit) in digits.into_iter().enumerate() {
            let index = size - 3 + i;
            block[index / 4] |= Simd::from_array(digit) << (8 * (index % 4)) as u32;
        }

        let [result, ..] = hash_fixed(block, size);
        let bitmask = (result & Simd::splat(0xfffff000)).simd_eq(Simd::splat(0)).to_bitmask();

        for i in bitmask.biterator() {
            let n = start + offset + i as u32;

            if result[i] & 0xffffff00 == 0 {
                shared.second.fetch_min(n, Ordering::Relaxed);
                shared.iter.stop();
            } else {
                shared.first.fetch_min(n, Ordering::Relaxed);
            }
        }
    }
}
