//! # Security Through Obscurity
//!
//! We can quickly eliminate decoys without needing an expensive sort by checking that the
//! frequency of checksum letters is non-increasing, letters of equal frequency are in alphabetical
//! order and that there are no intervening letters between any two frequencies.
//!
//! In part two, as the [Caesar cipher](https://en.wikipedia.org/wiki/Caesar_cipher) does
//! not change the length of words, we can also eliminate most candidates with a simple length
//! check and only decrypt a much smaller number of strings.
use crate::util::parse::*;

pub struct Room<'a> {
    name: &'a str,
    sector_id: u32,
}

pub fn parse(input: &str) -> Vec<Room<'_>> {
    input
        .lines()
        .filter_map(|line| {
            // The sector id and checksum are fixed size, leaving whatever is left over as the name.
            let (name, suffix) = line.split_at(line.len() - 11);
            let checksum = &suffix.as_bytes()[5..10];

            // Count the frequency of each letter, the frequency of each frequency `fof` and the
            // highest total frequency.
            let mut freq = [0; 26];
            let mut fof = [0; 26];
            let mut highest = 0;

            for b in name.bytes() {
                if b != b'-' {
                    let count = &mut freq[to_index(b)];

                    fof[*count] -= 1;
                    *count += 1;
                    fof[*count] += 1;

                    highest = highest.max(*count);
                }
            }

            // Filter real rooms vs decoys.
            let valid = freq[to_index(checksum[0])] == highest && rules(checksum, &freq, &mut fof);
            valid.then(|| Room { name, sector_id: suffix.unsigned() })
        })
        .collect()
}

pub fn part1(input: &[Room<'_>]) -> u32 {
    input.iter().map(|room| room.sector_id).sum()
}

pub fn part2(input: &[Room<'_>]) -> u32 {
    let target = b"northpole object storage";

    input
        .iter()
        .find(|room| {
            let bytes = room.name.as_bytes();
            let rotate = (room.sector_id % 26) as u8;

            // Quickly eliminate most rooms as the length of words doesn't change.
            bytes.len() == target.len()
                && bytes[9] == b'-'
                && bytes[16] == b'-'
                && bytes.iter().zip(target).all(|(&b, &t)| {
                    t == if b == b'-' { b' ' } else { (b - b'a' + rotate) % 26 + b'a' }
                })
        })
        .unwrap()
        .sector_id
}

/// Check each pair making sure that the frequency is non-increasing and that there are
/// no letters in between (`fof` should be zero for all intervening frequencies).
/// If the frequency is equal then also make sure letters are in alphabetical order.
fn rules(checksum: &[u8], freq: &[usize], fof: &mut [i32]) -> bool {
    checksum.array_windows().all(|&[a, b]| {
        let end = freq[to_index(a)];
        let start = freq[to_index(b)];
        fof[end] -= 1;
        (start, a) < (end, b) && (start + 1..=end).all(|i| fof[i] == 0)
    })
}

fn to_index(b: u8) -> usize {
    usize::from(b - b'a')
}
