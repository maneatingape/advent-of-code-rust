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
use crate::util::md5::*;

type Input = (String, usize);

/// Only the last block of the message is stored, with zeros after the end of the path.
#[derive(Clone, Copy)]
struct Path {
    x: u8,
    y: u8,
    index: usize,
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
    let input = input.trim();
    let mut size = 0;

    // Initial starting position is the top left corner.
    let mut start = Path { x: 0, y: 0, index: 0, state: INITIAL, block: [0; 64] };
    for byte in input.bytes() {
        start.push(size, byte);
        size += 1;
    }

    let mut todo = vec![start];
    let mut next = Vec::new();

    // Store the previous index and last step of each path to be able to rebuild the shortest path.
    let mut steps = vec![(0, ' ')];
    let mut shortest = String::new();
    let mut longest = 0;

    while !todo.is_empty() {
        let hashes = hash_paths(&todo, size);

        for (path, hash) in todo.drain(..).zip(hashes) {
            let Path { x, y, index, .. } = path;

            let mut walk = |x, y, step| {
                if x == 3 && y == 3 {
                    // Paths end at the vault in the bottom right room.
                    if longest == 0 {
                        shortest = rebuild(&steps, index, step);
                    }
                    longest = size + 1 - input.len();
                } else {
                    let mut path = Path { x, y, index: steps.len(), ..path };
                    path.push(size, step as u8);
                    next.push(path);
                    steps.push((index, step));
                }
            };

            if y > 0 && is_open(hash, 28) {
                walk(x, y - 1, 'U');
            }
            if y < 3 && is_open(hash, 24) {
                walk(x, y + 1, 'D');
            }
            if x > 0 && is_open(hash, 20) {
                walk(x - 1, y, 'L');
            }
            if x < 3 && is_open(hash, 16) {
                walk(x + 1, y, 'R');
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

/// Check if a door is open based on MD5 hex digit (b-f means open).
#[inline]
fn is_open(hash: u32, shift: u32) -> bool {
    ((hash >> shift) & 0xf) > 0xa
}

/// Follow the steps back to the start.
fn rebuild(steps: &[(usize, char)], mut index: usize, last: char) -> String {
    let mut path = vec![last];

    while index > 0 {
        let (previous, step) = steps[index];
        path.push(step);
        index = previous;
    }

    path.into_iter().rev().collect()
}

#[cfg(not(feature = "simd"))]
mod implementation {
    use super::*;

    pub(super) fn hash_paths(paths: &[Path], size: usize) -> Vec<u32> {
        let mut hashes = Vec::with_capacity(paths.len());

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

        hashes
    }
}

#[cfg(feature = "simd")]
mod implementation {
    use std::array::from_fn;
    use std::simd::prelude::*;

    use super::*;
    use crate::util::md5::simd::compress;

    const LANES: usize = 16;

    pub(super) fn hash_paths(paths: &[Path], size: usize) -> Vec<u32> {
        let mut hashes = Vec::with_capacity(paths.len());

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

        hashes
    }
}
