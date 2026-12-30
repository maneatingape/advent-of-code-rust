//! # Factory
//!
//! Machines have up to 13 buttons, so an unmodified brute force approach is infeasible. We use
//! [Gaussian elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) to reduce the
//! problem to a subspace of just the free variables, containing between zero and three dimensions,
//! then brute force search over the now much smaller solution space.
//!
//! ## Part One
//!
//! Pressing a button twice has no effect, so all operations are modulo two. This means that each
//! dimension adds only two possibilities, so there are at most 2⁰, 2¹, 2² or 2³ combinations to
//! check per machine. Column-style [Hermite normal form](https://en.wikipedia.org/wiki/Hermite_normal_form)
//! is an integer version of Gaussian elimination that reduces the equations to a particular
//! solution and between zero and three [basis vectors](https://en.wikipedia.org/wiki/Basis_(linear_algebra)).
//! Modulo two arithmetic uses bitwise XOR operations for speed.
//!
//! ## Part Two
//!
//! For part two, the free variables are initially limited to the minimum value of any joltage
//! that they affect. To speed up the search, as each free variable is assigned a value, it further
//! limits the valid possible values that the remaining variables can take. This effectively removes
//! a dimension from the search, since once a single variable is left, it has a linear effect on
//! cost and we can simply choose the cheapest value.
//!
//! For example, labeling the buttons `a` to `f`, from left to right:
//!
//! ```none
//! (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
//!
//! e + f = 3
//! b + f = 5
//! c + d + e = 4
//! a + b + d = 7
//! ```
//!
//! In matrix form:
//!
//! ```none
//!   a  b  c  d  e  f
//! [ 0  0  0  0  1  1 | 3 ]
//! [ 0  1  0  0  0  1 | 5 ]
//! [ 0  0  1  1  1  0 | 4 ]
//! [ 1  1  0  1  0  0 | 7 ]
//! ```
//!
//! In row echelon form:
//!
//! ```none
//!            v     v Free variables
//!   a  b  c  d  e  f
//! [ 1  0  0  1  0 -1 | 2 ]
//! [ 0  1  0  0  0  1 | 5 ]
//! [ 0  0  1  1  0 -1 | 1 ]
//! [ 0  0  0  0  1  1 | 3 ]
//! ```
//!
//! Since all variables must be pressed zero or more times, we know that:
//!
//! * `0 <= d <= 4`
//! * `0 <= f <= 3`
//!
//! The total number of button presses is `a + b + c + d + e + f = 11 - d + f`.
//! For example, if we set `d` to 3, then the presses become `8 + f`.
//!
//! Looking at row three, the possible values of `f` are now restricted to
//! `c + 3 - f = 1 => f = 2 + c => f >= 2`. Combined with the previous limit, this means
//! `f` is 2 or 3. Since the cost *increases* with `f`, we only need to check 2.
//!
//! ## Integer Math
//!
//! All operations use integer math only. Since pure Gaussian elimination allows fractional
//! solutions, answers are checked to make sure the coefficients divide exactly with no remainder.
//!
//! ## Breakdown
//!
//! For my input, the distribution of free variables was:
//!
//! | Free Variables | Machines | % of total |
//! | --- | --- | --- |
//! | 0 | 73 | 48% |
//! | 1 | 38 | 25% |
//! | 2 | 26 | 17% |
//! | 3 | 16 | 10% |
//!
//! This meant that `73 + 38 = 111 (73%)` of the machines had a direct solution with no brute force
//! needed, 26 needed a one-dimensional search and only 16 needed a two-dimensional search.
use std::array::from_fn;
use std::cmp::Reverse;

use crate::util::bitset::*;
use crate::util::math::*;
use crate::util::parse::*;

/// Round max supported buttons up to a power of two so that each equation row operation will
/// auto-vectorize. The last column is the joltage, allowing at most 15 buttons per machine.
const MAX_BUTTONS: usize = 16;
const JOLTAGE: usize = MAX_BUTTONS - 1;
/// Button indices are single digits, allowing at most 10 distinct joltages.
const MAX_JOLTAGES: usize = 10;

type Column = [i32; MAX_JOLTAGES];

/// In addition to the coefficients for each free variable, track its upper limit and how much it
/// affects the total cost when pressed.
struct Basis {
    limit: i32,
    cost: i32,
    vs: Column,
}

pub fn parse(input: &str) -> Vec<[&str; 3]> {
    input
        .lines()
        .map(|line| {
            let (lights, rest) = line.split_once(' ').unwrap();
            let (buttons, joltages) = rest.rsplit_once(' ').unwrap();
            [lights, buttons, joltages]
        })
        .collect()
}

pub fn part1(input: &[[&str; 3]]) -> u32 {
    input.iter().map(configure_lights).sum()
}

pub fn part2(input: &[[&str; 3]]) -> i32 {
    input.iter().map(configure_joltages).sum()
}

/// Button indices are always single digits, so parse quickly by only taking every second byte.
fn digits(button: &str) -> impl Iterator<Item = usize> {
    let (pairs, _) = button.as_bytes().as_chunks();
    pairs.iter().map(|&[_, digit]| digit.to_decimal())
}

/// Pressing a button twice has no effect, so simplify the solution modulo two using column-style
/// Hermite normal form.
fn configure_lights([lights, buttons, _]: &[&str; 3]) -> u32 {
    let width = lights.len() - 2;
    // Convert lights to a bitmask.
    let mut lights = lights[1..]
        .bytes()
        .enumerate()
        .fold(0, |lights, (i, b)| lights | (u32::from(b == b'#') << i));
    // Convert buttons to bitmasks, combining the H and U matrices together into the same row.
    let mut buttons: Vec<_> = buttons
        .split_ascii_whitespace()
        .zip(width..)
        .map(|(button, i)| digits(button).fold(1 << i, |mask, j| mask | (1 << j)))
        .collect();

    // Remove pivot rows one at a time so that only the basis vectors remain.
    for i in 0..width {
        let mask = 1 << i;

        if let Some(found) = buttons.iter().position(|button| button & mask != 0) {
            let pivot = buttons.swap_remove(found);
            // Include `lights` in the row operations so that it becomes the particular solution.
            buttons
                .iter_mut()
                .chain([&mut lights])
                .filter(|row| **row & mask != 0)
                .for_each(|row| *row ^= pivot);
        }
    }

    // Check each possible combination of zero or one presses of the free variables.
    (0..1 << buttons.len())
        .map(|i| i.biterator().fold(lights, |presses, j| presses ^ buttons[j]).count_ones())
        .min()
        .unwrap()
}

fn configure_joltages([_, buttons, joltages]: &[&str; 3]) -> i32 {
    // Build the initial matrix.
    let mut width = 0;
    let mut height = 0;
    let mut limits = [i32::MAX; MAX_BUTTONS];
    let mut equations = [[0; MAX_BUTTONS]; MAX_JOLTAGES];

    for joltage in joltages.iter_signed() {
        equations[height][JOLTAGE] = joltage;
        height += 1;
    }

    for button in buttons.split_ascii_whitespace() {
        for row in digits(button) {
            equations[row][width] = 1;
            limits[width] = limits[width].min(equations[row][JOLTAGE]);
        }
        width += 1;
    }

    // Gaussian elimination to simplify the search space.
    let mut rank = 0;
    let mut last = width;

    while rank < height && rank < last {
        if let Some(found) = (rank..height).find(|&row| equations[row][rank] != 0) {
            equations.swap(rank, found);
            let sign = equations[rank][rank].signum();
            let pivot = equations[rank].map(|c| sign * c);

            for equation in &mut equations[..height] {
                let coefficient = equation[rank];

                if coefficient != 0 {
                    equation
                        .iter_mut()
                        .zip(pivot)
                        .for_each(|(a, b)| *a = pivot[rank] * *a - coefficient * b);
                }
            }

            // Restore the pivot row.
            equations[rank] = pivot;
            rank += 1;
        } else {
            // Move free variables to the last columns for convenience.
            last -= 1;
            limits.swap(rank, last);
            equations.iter_mut().for_each(|row| row.swap(rank, last));
        }
    }

    // Scale each equation so that all pivots are the same.
    let lcm = (0..rank).map(|i| equations[i][i]).fold(1, i32::lcm);

    for (i, equation) in equations[..rank].iter_mut().enumerate() {
        let scale = lcm / equation[i];
        equation.iter_mut().for_each(|c| *c *= scale);
    }

    // Construct basis vectors from free variables.
    let rhs: Column = from_fn(|row| equations[row][JOLTAGE]);
    let presses = rhs.iter().sum();
    let mut basis = Vec::from_fn(width - rank, |i| {
        let col = rank + i;
        let limit = limits[col];
        let vs = from_fn(|row| equations[row][col]);
        let cost = lcm - vs.iter().sum::<i32>();
        Basis { limit, cost, vs }
    });

    // Search the variables that change the number of presses the most first,
    // as this prunes bad solutions much earlier.
    basis.sort_unstable_by_key(|b| Reverse(b.cost.abs()));
    recurse(lcm, &basis, rhs, presses, i32::MAX) / lcm
}

/// Search over the free variables, returning the smaller of `best` and the minimum number of
/// presses found, both scaled by `lcm`.
fn recurse(lcm: i32, basis: &[Basis], rhs: Column, presses: i32, mut best: i32) -> i32 {
    // Once all free variables are fixed, the solution is only valid if it consists of integers.
    let Some((Basis { limit, cost, vs }, remaining)) = basis.split_first() else {
        let valid = rhs.iter().all(|rhs| rhs % lcm == 0);
        return if valid { presses } else { best };
    };

    // Largest possible value of each equation and largest possible reduction in presses
    // from the remaining free variables.
    let mut largest = rhs;
    let mut reduction = 0;

    for Basis { limit, cost, vs } in remaining {
        largest.iter_mut().zip(vs).for_each(|(largest, v)| *largest -= v.min(&0) * limit);
        reduction += cost.min(&0) * limit;
    }

    // Find the range of values that keeps every equation non-negative.
    let mut lower = 0;
    let mut upper = *limit;

    for (largest, &v) in largest.iter().zip(vs) {
        if v > 0 {
            upper = upper.min(largest / v);
        } else if v < 0 {
            lower = lower.max((largest + v + 1) / v);
        }
    }

    // Iterate in order of increasing presses to find good solutions early for pruning.
    let (start, step) = if *cost >= 0 { (lower, 1) } else { (upper, -1) };

    for i in 0..upper - lower + 1 {
        let n = start + i * step;
        let presses = presses + n * cost;

        if presses + reduction >= best {
            break;
        }

        let rhs = from_fn(|row| rhs[row] - n * vs[row]);
        best = recurse(lcm, remaining, rhs, presses, best);
    }

    best
}
