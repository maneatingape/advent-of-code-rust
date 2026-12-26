//! # Two Steps Forward
//!
//! Breadth-first search over every possible path. The first path to reach the vault is the
//! shortest and the last one is the longest.
//!
//! Paths are up to several hundred steps long but MD5 processes a message in blocks of 64 bytes.
//! Extending a path only changes its last block, so each path stores the state of the hash after
//! all previous blocks instead of hashing them again for every step.
//!
//! All paths in the same round of the search have the same length. This means that the padding is
//! also the same, so the SIMD variant can hash multiple paths at once.
use self::implementation::*;
use crate::util::bitset::*;
use crate::util::md5::*;

type Input = (String, usize);

/// Only the last block of the message is stored, with zeros after the end of the path.
#[derive(Clone, Copy)]
struct Path {
    x: u8,
    y: u8,
    state: [u32; 4],
    block: [u8; 64],
}

impl Path {
    /// Add one byte to a message of `size` bytes, updating the state each time a block is full.
    fn push(&mut self, size: usize, byte: u8) {
        self.block[size % 64] = byte;

        if size % 64 == 63 {
            self.state = compress(self.state, &self.block);
            self.block = [0; 64];
        }
    }
}

pub fn parse(input: &str) -> Input {
    let input = input.trim().as_bytes();
    let mut size = input.len();

    // Initial starting position is the top left corner.
    let mut start = Path { x: 0, y: 0, state: INITIAL, block: [0; 64] };
    start.block[..size].copy_from_slice(input);

    let mut todo = vec![start];
    let mut next = Vec::new();
    let mut hashes = Vec::new();

    let mut shortest = String::new();
    let mut longest = 0;

    while !todo.is_empty() {
        hash_paths(&todo, size, &mut hashes);

        for (path, hash) in todo.drain(..).zip(hashes.drain(..)) {
            for offset in open_doors(path.x, path.y, hash).biterator() {
                let (x, y, step) = match offset {
                    28 => (path.x, path.y - 1, b'U'),
                    24 => (path.x, path.y + 1, b'D'),
                    20 => (path.x - 1, path.y, b'L'),
                    _ => (path.x + 1, path.y, b'R'),
                };

                if x == 3 && y == 3 {
                    // Paths end at the vault in the bottom right room. Inputs are 8 characters, so
                    // assume that the shortest path is less than 56 steps and fits in one block.
                    if longest == 0 {
                        shortest.push_str(str::from_utf8(&path.block[input.len()..size]).unwrap());
                        shortest.push(step as char);
                    }
                    longest = size + 1 - input.len();
                } else {
                    let mut path = Path { x, y, ..path };
                    path.push(size, step);
                    next.push(path);
                }
            }
        }

        (todo, next) = (next, todo);
        size += 1;
    }

    (shortest, longest)
}

pub fn part1(input: &Input) -> &str {
    &input.0
}

pub fn part2(input: &Input) -> usize {
    input.1
}

/// Bitmask of the doors that lead to another room and are open, using the lowest bit of each hex
/// digit. Digits `b` to `f` mean open. Combining the checks for all four doors is faster than
/// branching on each one, as the hash makes the branches unpredictable.
#[inline]
fn open_doors(x: u8, y: u8, hash: u32) -> u32 {
    let open = (hash >> 3) & ((hash >> 2) | ((hash >> 1) & hash));
    let up = u32::from(y > 0) << 28;
    let down = u32::from(y < 3) << 24;
    let left = u32::from(x > 0) << 20;
    let right = u32::from(x < 3) << 16;
    open & (up | down | left | right)
}

#[cfg(not(feature = "simd"))]
mod implementation {
    use super::*;

    pub(super) fn hash_paths(paths: &[Path], size: usize, hashes: &mut Vec<u32>) {
        for &Path { mut state, mut block, .. } in paths {
            block[size % 64] = 0x80;

            // The message length needs another block if there are less than 8 bytes left.
            if size % 64 >= 56 {
                state = compress(state, &block);
                block = [0; 64];
            }

            block[56..].copy_from_slice(&(8 * size).to_le_bytes());
            hashes.push(compress(state, &block)[0].to_be());
        }
    }
}

#[cfg(feature = "simd")]
mod implementation {
    use std::array::from_fn;
    use std::simd::prelude::*;

    use super::*;
    use crate::util::md5::simd::compress;

    const LANES: usize = 16;

    pub(super) fn hash_paths(paths: &[Path], size: usize, hashes: &mut Vec<u32>) {
        for chunk in paths.chunks(LANES) {
            // Fill any unused lanes with the last path.
            let lanes: [&Path; LANES] = from_fn(|i| &chunk[i.min(chunk.len() - 1)]);
            let mut state = from_fn(|i| Simd::from_array(lanes.map(|path| path.state[i])));
            let mut m = from_fn(|i| {
                Simd::from_array(lanes.map(|path| {
                    let slice = &path.block[4 * i..4 * i + 4];
                    u32::from_le_bytes(slice.try_into().unwrap())
                }))
            });
            m[(size % 64) / 4] |= Simd::splat(0x80 << (8 * (size % 4)));

            // The message length needs another block if there are less than 8 bytes left.
            if size % 64 >= 56 {
                state = compress(state, m);
                m = [Simd::splat(0); 16];
            }

            m[14] = Simd::splat(8 * size as u32);
            let [result, ..] = compress(state, m);
            hashes.extend_from_slice(&result.swap_bytes()[..chunk.len()]);
        }
    }
}
