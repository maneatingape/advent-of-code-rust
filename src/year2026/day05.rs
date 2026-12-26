//! # Rhythmic Factory
//!
//! Both parts use a [breadth-first search](https://en.wikipedia.org/wiki/Breadth-first_search)
//! to find all possibilities starting from zero. Since numbers are at most 4 digits, we can use a
//! few tricks to speed things up.
//!
//! First, all 10,000 possible before => after values for each button can be precomputed up front.
//! This may seem inefficient. However, by carefully writing the code without branches, the compiler
//! can auto-vectorize the code to use SIMD instructions.
//!
//! Next, instead of using a [`VecDeque`] for the BFS frontier, we use a fixed-size queue.
//! By always writing to the queue, but only updating the tail index as a conditional move,
//! the compiler will auto-vectorize the computation for each element in the queue.
//!
//! [`VecDeque`]: std::collections::VecDeque
use crate::util::parse::*;

type Input = Vec<Vec<i16>>;

/// Precompute all 10,000 before => after values for each button.
pub fn parse(input: &str) -> Input {
    input
        .split_ascii_whitespace()
        .map(|token| match token.as_bytes()[1..] {
            [a, b']'] => fill(|n| n.saturating_mul(10).saturating_add(digit(a))),
            [b'*', a, _] => fill(|n| n.saturating_mul(digit(a))),
            [b'/', a, _] => fill(|n| n / digit(a)),
            [a, b'-', _, b, _] => fill(|n| replace(n, digit(a), digit(b))),
            [b'o', ..] => fill(octal),
            [b'b', ..] => fill(|n| n / 10),
            _ => unreachable!(),
        })
        .collect()
}

pub fn part1(input: &Input) -> usize {
    bfs(input, 3)
}

pub fn part2(input: &Input) -> usize {
    bfs(input, 10_000)
}

/// Branchless BFS that allows the compiler to auto-vectorize.
fn bfs(buttons: &Input, limit: usize) -> usize {
    let mut numbers = vec![0; 10_001];
    let mut seen = [false; 10_001];
    let mut head = 0;
    let mut tail = 1;
    let mut round = 0;

    // Use 10,000 as a sentinel value.
    seen[0] = true;
    seen[10_000] = true;

    while head < tail && round < limit {
        let (current, next) = numbers.split_at_mut(tail);
        let todo = &current[head..];
        let mut added = 0;

        // Outer loop over buttons, so that the inner loop is a simple lookup from the same vec
        // that can be vectorized.
        for button in buttons {
            for &n in todo {
                let number = (button[n] as usize).min(10_000);
                next[added] = number;
                added += usize::from(!seen[number]);
                seen[number] = true;
            }
        }

        head = tail;
        tail += added;
        round += 1;
    }

    numbers[..tail].iter().sum()
}

fn digit(b: u8) -> i16 {
    b.to_decimal()
}

/// The compiler will auto-vectorize the loop.
fn fill(f: impl Fn(i16) -> i16) -> Vec<i16> {
    (0..10_000).map(f).collect()
}

/// Branchless conversion from decimal to octal.
fn octal(n: i16) -> i16 {
    let d0 = n % 8;
    let d1 = (n / 8) % 8;
    let d2 = (n / 64) % 8;
    let d3 = (n / 512) % 8;
    let d4 = (n / 4096) % 8;

    10_000 * d4 + 1_000 * d3 + 100 * d2 + 10 * d1 + d0
}

/// Branchless replacement of digit `a` with `b`.
fn replace(n: i16, a: i16, b: i16) -> i16 {
    let d0 = n % 10;
    let d1 = (n / 10) % 10;
    let d2 = (n / 100) % 10;
    let d3 = (n / 1000) % 10;

    let delta = i16::from(d0 == a)
        + 10 * i16::from(d1 == a && n >= 10)
        + 100 * i16::from(d2 == a && n >= 100)
        + 1000 * i16::from(d3 == a && n >= 1000);

    n + delta * (b - a)
}
