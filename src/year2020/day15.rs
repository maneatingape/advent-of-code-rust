//! # Rambunctious Recitation
//!
//! For efficiency the `vec` storing the last previously spoken turn of numbers is `u32`.
//! Each difference is at least one so zero is used as a special value to indicate numbers not
//! seen before.
//!
//! Each number depends on the previous one, so the solution can't be parallelized and execution
//! time is dominated by memory latency and branch mispredictions. Three things help:
//!
//! * Most large numbers over a certain threshold are spoken only once. Storing if numbers have been
//!   seen before in a compact bitset prevents expensive reads to main memory and halves the time
//!   needed for the solution.
//! * Zero is spoken only after a new number, so both turns are handled together. This removes the
//!   check for zero from the main loop and allows the last turn that zero was spoken to be stored
//!   in a dedicated variable.
//! * Numbers are always less than the current turn. This means that the bitset is not needed until
//!   the turn reaches the threshold, so a simpler loop handles the early turns, including the
//!   special case of zero being spoken for the first time.
use std::mem::replace;

use crate::util::parse::*;

const THRESHOLD: usize = 0x10000;

pub fn parse(input: &str) -> Vec<usize> {
    input.iter_unsigned().collect()
}

pub fn part1(input: &[usize]) -> usize {
    play(input, 2020)
}

pub fn part2(input: &[usize]) -> usize {
    play(input, 30_000_000)
}

fn play(input: &[usize], rounds: usize) -> usize {
    let (&(mut last), starting) = input.split_last().unwrap();

    let mut turn = input.len();
    let mut spoken = vec![0; rounds];

    for (&n, i) in starting.iter().zip(1..) {
        spoken[n] = i;
    }

    // All numbers are smaller than the threshold during the early turns. Finish on a non-zero
    // number so that the main loop only encounters zero immediately after a new number.
    while turn < rounds && (turn < THRESHOLD || last == 0) {
        let previous = replace(&mut spoken[last], turn as u32) as usize;
        last = if previous == 0 { 0 } else { turn - previous };
        turn += 1;
    }

    let mut zeroth = spoken[0] as usize;
    let mut seen = vec![0_u64; rounds / 64];

    while turn < rounds {
        // An array of 30 million `u32`s needs 120 MB of memory, which exceeds most caches.
        // Reading from random locations in this large array goes to main memory, which is slow.
        // Store if a number has been seen before in a compact bitset, needing only a more
        // cache-friendly 4 MB. Smaller numbers occur frequently so skip the bitset check.
        let base = last / 64;
        let mask = 1 << (last % 64);

        let previous = if last < THRESHOLD || seen[base] & mask != 0 {
            spoken[last] as usize
        } else {
            seen[base] |= mask;
            0
        };
        spoken[last] = turn as u32;

        if previous == 0 {
            // The number is new, so zero is always spoken next.
            turn += 1;
            if turn == rounds {
                return 0;
            }
            last = turn - replace(&mut zeroth, turn);
        } else {
            last = turn - previous;
        }
        turn += 1;
    }

    last
}
