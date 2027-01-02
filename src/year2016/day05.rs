//! # How About a Nice Game of Chess?
//!
//! Essentially, a repeat of [`Year 2015 Day 4`]. We brute force MD5 hashes as quickly as
//! possible in parallel in blocks of 1000 at a time.
//!
//! [`Year 2015 Day 4`]: crate::year2015::day04
use std::array::from_fn;
use std::fmt::NumBuffer;
use std::sync::Mutex;

use self::implementation::*;
use crate::util::md5::*;
use crate::util::thread::*;

struct Shared {
    prefix: String,
    digits: [u32; 1000],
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
        digits: from_fn(to_digits),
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

/// Pack a number less than 1000 as three ASCII digits into the low bytes of a little-endian word.
fn to_digits(n: usize) -> u32 {
    let [hundreds, tens, ones] = [n / 100, (n / 10) % 10, n % 10].map(|digit| digit as u32);
    0x303030 | hundreds | (tens << 8) | (ones << 16)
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

            let index = (size - 3) / 4;
            let shift = 8 * ((size - 3) % 4);

            for (n, &digits) in (0..).zip(&shared.digits) {
                let mut block = prefix;

                // Format macro is very slow, so copy digits directly. The last three digits of the
                // prefix are always ASCII zero `0x30`, so can be replaced using bitwise OR. Digits
                // that don't fit in the first word spill over to the next word.
                block[index] |= digits << shift;
                block[index + 1] |= (digits >> 8) >> (24 - shift);

                check_hash(&mut block, size, offset + n, shared);
            }
        }
    }
}

#[cfg(feature = "simd")]
mod implementation {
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
        let index = (size - 3) / 4;
        let shift = 8 * ((size - 3) % 4) as u32;
        let digits = Simd::from_slice(&shared.digits[offset as usize..]);

        // Format macro is very slow, so copy digits directly. The last three digits of the prefix
        // are always ASCII zero `0x30`, so can be replaced using bitwise OR. Digits that don't fit
        // in the first word spill over to the next word. The other words stay the same.
        block[index] = Simd::splat(prefix[index]) | (digits << shift);
        block[index + 1] = Simd::splat(prefix[index + 1]) | ((digits >> 8) >> (24 - shift));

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
