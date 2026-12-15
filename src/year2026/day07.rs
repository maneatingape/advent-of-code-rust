//! # Lava Flows
use std::cmp::Ordering::*;
use std::iter::from_fn;
use std::mem::swap;

use crate::util::hash::*;
use crate::util::math::*;
use crate::util::parse::*;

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
        match next {
            Equation::At(a, t, u) => equation.extend([(a, 1), (T, t), (U, u)]),
            Equation::From(a, b, t, u) => equation.extend([(a, 1), (b, -1), (T, t), (U, u)]),
            Equation::Between(a, b, c) => equation.extend([(a, 2), (b, -1), (c, -1)]),
        }

        equation.sort_unstable_by_key(|&(col, _)| col);

        while let Some((from, to)) = equation.first().and_then(|&(col, _)| pivots[col]) {
            eliminate(&terms[from..to], &mut equation, &mut temp);
        }

        if let Some(&(col, _)) = equation.first() {
            let start = terms.len();
            terms.append(&mut equation);
            pivots[col] = Some((start, terms.len()));
        }
    }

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

fn eliminate(pivot_row: &[Term], equation: &mut Vec<Term>, temp: &mut Vec<Term>) {
    let (pivot, other) = (pivot_row[0].1, equation[0].1);
    let gcd = other.gcd(pivot);
    let (first, second) = (pivot / gcd, -other / gcd);
    let (mut i, mut j) = (1, 1);

    while let (Some(&(col_a, a)), Some(&(col_b, b))) = (equation.get(i), pivot_row.get(j)) {
        match col_a.cmp(&col_b) {
            Less => {
                temp.push((col_a, first * a));
                i += 1;
            }
            Greater => {
                temp.push((col_b, second * b));
                j += 1;
            }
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

    temp.extend(equation[i..].iter().map(|&(col, a)| (col, first * a)));
    temp.extend(pivot_row[j..].iter().map(|&(col, b)| (col, second * b)));

    swap(equation, temp);
    temp.clear();
}

fn equations(input: &str) -> impl Iterator<Item = Equation> {
    let mut indices = FastMap::with_capacity(1_000);
    indices.extend([(to_key("SHOVEL"), SHOVEL), (to_key("X"), X)]);

    let mut index = move |id| {
        let size = indices.len();
        *indices.entry(to_key(id)).or_insert(size)
    };

    let mut tokens = input.split_ascii_whitespace();
    from_fn(move || {
        let name = tokens.next()?;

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

fn to_key(id: &str) -> u32 {
    id.bytes().fold(0, |acc, b| (acc << 5) | u32::from(b & 31))
}
