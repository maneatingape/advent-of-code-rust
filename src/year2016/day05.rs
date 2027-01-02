//! # How About a Nice Game of Chess?
//!
//! Essentially, a repeat of [`Year 2015 Day 4`]. We brute force MD5 hashes as quickly as
//! possible in parallel in blocks of 1000 at a time.
//!
//! [`Year 2015 Day 4`]: crate::year2015::day04
use std::fmt::NumBuffer;
use std::sync::Mutex;

use self::implementation::*;
use crate::util::md5::*;
use crate::util::thread::*;

struct Shared {
    prefix: String,
    iter: AtomicIter,
    mutex: Mutex<Exclusive>,
}

struct Exclusive {
    found: Vec<(u32, u32)>,
    mask: u16,
}

pub fn parse(input: &str) -> Vec<u32> {
    let shared = Shared {
        prefix: input.trim().to_owned(),
        iter: AtomicIter::new(1000, 1000),
        mutex: Mutex::new(Exclusive { found: Vec::new(), mask: 0 }),
    };

    // Handle the first 999 numbers specially as the number of digits varies.
    for n in 1..1000 {
        let (mut block, size) = format_string(&shared.prefix, n);
        check_hash(&mut block, size, n, &shared);
    }

    // Use as many cores as possible to parallelize the remaining search.
    spawn(|| worker(&shared));

    let mut found = shared.mutex.into_inner().unwrap().found;
    found.sort_unstable();
    found.into_iter().map(|(_, n)| n).collect()
}

pub fn part1(input: &[u32]) -> String {
    let password = input.iter().take(8).fold(0, |acc, n| (acc << 4) | (n >> 8));
    format!("{password:08x}")
}

pub fn part2(input: &[u32]) -> String {
    let mut password = 0;
    let mut mask = 0xffffffff;

    for n in input {
        let sixth = n >> 8;
        if sixth < 8 {
            let shift = 4 * (7 - sixth);
            let seventh = (n >> 4) & 0xf;
            password |= (seventh << shift) & mask;
            mask &= !(0xf << shift);
        }
    }

    format!("{password:08x}")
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

    if result & 0xfffff000 == 0 {
        let mut exclusive = shared.mutex.lock().unwrap();

        exclusive.found.push((n, result));
        exclusive.mask |= 1 << (result >> 8);

        if exclusive.mask & 0xff == 0xff {
            shared.iter.stop();
        }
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

        if bitmask != 0 {
            let mut exclusive = shared.mutex.lock().unwrap();

            for i in bitmask.biterator() {
                exclusive.found.push((start + offset + i as u32, result[i]));
                exclusive.mask |= 1 << (result[i] >> 8);

                if exclusive.mask & 0xff == 0xff {
                    shared.iter.stop();
                }
            }
        }
    }
}
