//! # Lava Flows
//!
//! Each location can be written as an equation, using `t` and `u` to represent the constant
//! coordinates of points. For example:
//!
//! * `X is at 123,456` => `X + 123t + 456u = 0`
//! * `Y is -2,+8 from X` => `Y - 2t + 8u = X` => `Y - 2t + 8u - X = 0`
//! * `Z is between X and Y` => `Z = (X + Y) / 2` => `2Z - X - Y = 0`
//!
//! The input results in a system of approximately 900 simultaneous equations that can be solved
//! using [Gaussian Elimination](https://en.wikipedia.org/wiki/Gaussian_elimination).
//! Since we only need the values of `SHOVEL` and `X`, we can leave the matrix in
//! [row echelon form](https://en.wikipedia.org/wiki/Row_echelon_form) as long as `SHOVEL` and `X`
//! are the last 2 columns along with the constants `t` and `u`.
//!
//! Transforming the example into a matrix:
//!
//! ```none
//!     A   B   C   D   E   G   H   F  SHOVEL       t      u
//! [   1   0   0   0   0   0   0   0     0   | 10606  13707 ]  A is at 10606,13707
//! [  -1   1   0   0   0   0   0   0     0   |    17   -161 ]  B is +17,-161 from A
//! [   0   0   1  -1   0   0   0   0     0   |   -91     60 ]  C is -91,+60 from D
//! [   0   0   0   0   1   0   0   0     0   | 10379  13888 ]  E is at 10379,13888
//! [   0   0   0   0   0   1  -1   0     0   |     0      0 ]  G is +0,-0 from H
//! [   0   0  -1   0   0   0   0  -1     2   |     0      0 ]  SHOVEL is between F and C
//! [   0   0   0   0   0   0   0   1     0   |  9960  13817 ]  F is at 9960,13817
//! [   0  -1   0   2  -1   0   0   0     0   |     0      0 ]  D is between E and B
//! ```
//!
//! In row echelon form this becomes:
//!
//! ```none
//!     A   B   C   D   E   G   H   F  SHOVEL       t      u
//! [   1   0   0   0   0   0   0   0     0   | 10606  13707 ]
//! [   0   1   0   0   0   0   0   0     0   | 10623  13546 ]
//! [   0   0   1  -1   0   0   0   0     0   |   -91     60 ]
//! [   0   0   0  -1   0   0   0  -1     2   |   -91     60 ]
//! [   0   0   0   0   1   0   0   0     0   | 10379  13888 ]
//! [   0   0   0   0   0   1  -1   0     0   |     0      0 ]
//! [   0   0   0   0   0   0   0   1     0   |  9960  13817 ]
//! [   0   0   0   0   0   0   0   0     4   | 40740  55188 ]
//! ```
//!
//! `H` is a free variable with no pivot as it's only ever relative to `G`, but this is fine since
//! we don't need to solve for all variables, only `SHOVEL` and `X`. The last row is
//! `4 SHOVEL + 40740t + 55188u = 0` so `SHOVEL = 40740 / 4, 55188 / 4 = 10185,13797`.
//!
//! This is similar to [`Year 2025 Day 10`], which also required solving simultaneous equations,
//! but unlike that day the matrix is [sparse](https://en.wikipedia.org/wiki/Sparse_matrix),
//! meaning most of the elements are zero.
//!
//! To solve efficiently we store only the non-zero coefficients of each row, packing them into a
//! single "terms" `vec` to minimize expensive allocations. A second "pivots" `vec` stores the
//! ranges of each row within the "terms" vec. Then we reduce each row on the fly, so that it does
//! not contain any columns to the left. This means that each row doesn't change after it's written.
//!
//! [`Year 2025 Day 10`]: crate::year2025::day10
use std::cmp::Ordering::*;
use std::iter::from_fn;
use std::mem::swap;

use crate::util::hash::*;
use crate::util::math::*;
use crate::util::parse::*;

/// SHOVEL and X must be reduced last, so choose an arbitrary column value that is larger than the
/// expected number of equations.
const SHOVEL: usize = 1001;
const X: usize = 1002;
const T: usize = 1003;
const U: usize = 1004;

type Input = [String; 2];
type Term = (usize, i32);

enum Equation {
    At(usize, i32, i32),
    From(usize, usize, i32, i32),
    Between(usize, usize, usize),
}

pub fn parse(input: &str) -> Input {
    let mut equation = Vec::new();
    let mut temp = Vec::new();
    let mut terms = Vec::with_capacity(5_000);
    let mut pivots = vec![None; X + 1];

    for next in equations(input) {
        // Convert each location into matrix coefficients.
        match next {
            Equation::At(a, t, u) => equation.extend([(a, 1), (T, t), (U, u)]),
            Equation::From(a, b, t, u) => equation.extend([(a, 1), (b, -1), (T, t), (U, u)]),
            Equation::Between(a, b, c) => equation.extend([(a, 2), (b, -1), (c, -1)]),
        }

        // Columns are sorted in increasing order so that we can merge equations together
        // efficiently in `O(n)` time.
        equation.sort_unstable_by_key(|&(col, _)| col);

        // Keep eliminating any columns to the left that have already been used as pivots.
        while let Some((from, to)) = equation.first().and_then(|&(col, _)| pivots[col]) {
            eliminate(&terms[from..to], &mut equation, &mut temp);
        }

        // If there are any terms left over, then the leftmost column becomes the pivot for
        // subsequent equations.
        if let Some(&(col, _)) = equation.first() {
            let start = terms.len();
            terms.append(&mut equation);
            pivots[col] = Some((start, terms.len()));
        }
    }

    // We know that both parts can be solved, so their equations won't contain any free variables.
    [SHOVEL, X].map(|target| {
        let (from, to) = pivots[target].unwrap();
        let [(_, coefficient), (_, t), (_, u)] = terms[from..to] else { unreachable!() };
        format!("{},{}", t / coefficient, u / coefficient)
    })
}

pub fn part1(input: &Input) -> &str {
    &input[0]
}

pub fn part2(input: &Input) -> &str {
    &input[1]
}

/// Gaussian Elimination row operation that subtracts a multiple of the pivot row from a multiple
/// of the target row in order to eliminate a variable.
fn eliminate(pivot_row: &[Term], equation: &mut Vec<Term>, temp: &mut Vec<Term>) {
    // To prevent coefficients overflowing `i32`, reduce the multipliers by their greatest common
    // divisor.
    let (pivot, other) = (pivot_row[0].1, equation[0].1);
    let gcd = other.gcd(pivot);
    // Subtract the pivot row from the equation. We know that the pivot column will cancel
    // out, so we can start the indices at 1 instead of 0.
    let (first, second) = (pivot / gcd, -other / gcd);
    let (mut i, mut j) = (1, 1);

    // Combine the coefficients in sorted order. This is very similar to the inner loop of the
    // [merge sort algorithm](https://en.wikipedia.org/wiki/Merge_sort).
    while let (Some(&(col_a, a)), Some(&(col_b, b))) = (equation.get(i), pivot_row.get(j)) {
        match col_a.cmp(&col_b) {
            // Variable exists only in one equation.
            Less => {
                temp.push((col_a, first * a));
                i += 1;
            }
            Greater => {
                temp.push((col_b, second * b));
                j += 1;
            }
            // Variable exists in both equations.
            Equal => {
                let coefficient = first * a + second * b;
                if coefficient != 0 {
                    temp.push((col_a, coefficient));
                }
                i += 1;
                j += 1;
            }
        }
    }

    // Add any remaining terms. One or both of these slices will always be empty.
    temp.extend(equation[i..].iter().map(|&(col, a)| (col, first * a)));
    temp.extend(pivot_row[j..].iter().map(|&(col, b)| (col, second * b)));

    swap(equation, temp);
    temp.clear();
}

/// Parse the input on the fly, returning an iterator. Uses closures to capture the local
/// stateful variables from the function.
fn equations(input: &str) -> impl Iterator<Item = Equation> {
    // Assign column indices to each variable in ascending order as they are encountered.
    // The exceptions are SHOVEL and X, since we need them to be reduced last.
    let mut indices = FastMap::with_capacity(1_000);
    indices.extend([(to_key("SHOVEL"), SHOVEL), (to_key("X"), X)]);

    let mut index = move |id| {
        let size = indices.len();
        *indices.entry(to_key(id)).or_insert(size)
    };

    // Each location is 4 to 6 tokens, so parse a variable number of tokens until the input is done.
    let mut tokens = input.split_ascii_whitespace();
    from_fn(move || {
        let name = tokens.next()?;

        // Skip the "is" token.
        Some(match tokens.nth(1).unwrap() {
            "at" => {
                let (t, u) = tokens.next().unwrap().split_once(',').unwrap();
                Equation::At(index(name), t.signed(), u.signed())
            }
            "between" => {
                let x = tokens.next().unwrap();
                let y = tokens.nth(1).unwrap();
                Equation::Between(index(name), index(x), index(y))
            }
            delta => {
                let (t, u) = delta.split_once(',').unwrap();
                let x = tokens.nth(1).unwrap();
                Equation::From(index(name), index(x), t.signed(), u.signed())
            }
        })
    })
}

/// We could hash the `&str` key directly, but it's faster to first convert each location name
/// to a `u32`, assuming that each location name is at most 6 ASCII uppercase letters.
fn to_key(id: &str) -> u32 {
    id.bytes().fold(0, |acc, b| (acc << 5) | u32::from(b & 31))
}
