//! # Fulminating Farmland
//!
//! ## Part One
//!
//! We assign indices in order to each of the colors. Then part one is the sum of the distances
//! between each pair of colors, including a transition from `r` to the start. For jumps that wrap
//! around, first add 6 so that all values remain positive and we can use unsigned integers without
//! underflow. For example:
//!
//! `g => o = 6 + 1 - 3 = 4 distance`
//!
//! If we expand the sum, we also notice a telescoping sum so we can simplify the loop to only
//! counting the number of times the index wraps around.
//!
//! `ans = 6 * wraps + final - initial`
//!
//! ## Part Two
//!
//! To maximize the total length, we first make the observation that the distance 6 between
//! identical letters is the most that we can do at one step. So we want to group identical
//! letters together and optimize only the order of the groups.
//!
//! Next the optimal group order must be `r` => `v` => `b` => `g` => `y` => `o` so that the first
//! jump is 6 and subsequent transitions between groups are 5. For example:
//!
//! ```none
//! rybryby => rrbbyyy => (2 * 6) + (0 * 6 - 1) + (2 * 6 - 1) + (0 * 6 - 1) + (3 * 6 - 1) = 38
//!                       rr        <missing v>   bb            <missing g>   yyy
//! ```
//!
//! Two further insights:
//! * The missing trailing `o` does not contribute to the total.
//! * The sum of the letters multiplied by 6 is just the total length of the string, multiplied
//!   by 6. We don't need the individual letter frequencies.
//!
//! This means that the final formula is `6 * <program length> - <furthest letter from r>`.
//! This formula is also instantly deriveable from the telescoping sum formula.
use std::iter::once;

/// Add a transition from `r` to the start of the vec, in order to make part one simpler.
pub fn parse(input: &str) -> Vec<usize> {
    once(6).chain(input.trim().bytes().map(to_index)).collect()
}

pub fn part1(input: &[usize]) -> usize {
    6 * input.array_windows().map(|&[from, to]| usize::from(to <= from)).sum::<usize>()
        + input.last().unwrap()
        - to_index(b'r')
}

/// Find the furthest letter from `r`, then plug it into the formula derived above.
/// Subtract 1 from the length since we added a leading `r`.
pub fn part2(input: &[usize]) -> usize {
    let furthest = input.iter().map(|&n| 6 - n).max().unwrap();
    6 * (input.len() - 1) - furthest
}

#[inline]
fn to_index(b: u8) -> usize {
    match b {
        b'r' => 6, // Sneaky trick. Make this 6 so that the distance from `r` to itself is zero.
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}
