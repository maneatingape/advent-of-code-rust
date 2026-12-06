//! # Lava Flows
use std::mem::take;

use crate::util::hash::*;
use crate::util::math::*;
use crate::util::parse::*;

type Input = (String, String);

const T: &str = "t";
const U: &str = "u";

pub fn parse(input: &str) -> Input {
    let mut tokens = Vec::new();
    let mut rows = Vec::new();
    let mut columns = FastMap::new();

    for (i, line) in input.lines().enumerate() {
        tokens.clear();
        tokens.extend(line.split([' ', ',']));

        match tokens[..] {
            [x, "is", "at", t, u] => {
                rows.push(FastMap::build([(x, 1), (T, t.signed()), (U, u.signed())]));
                columns.entry(x).or_insert_with(Vec::new).push(i);
            }
            [y, "is", t, u, "from", x] => {
                rows.push(FastMap::build([(y, 1), (T, t.signed()), (U, u.signed()), (x, -1)]));
                columns.entry(y).or_insert_with(Vec::new).push(i);
                columns.entry(x).or_insert_with(Vec::new).push(i);
            }
            [z, "is", "between", x, "and", y] => {
                rows.push(FastMap::build([(z, 2), (x, -1), (y, -1)]));
                columns.entry(z).or_insert_with(Vec::new).push(i);
                columns.entry(x).or_insert_with(Vec::new).push(i);
                columns.entry(y).or_insert_with(Vec::new).push(i);
            }
            _ => unreachable!(),
        }
    }

    let ids: Vec<_> = columns.keys().copied().collect();
    let mut used = vec![false; rows.len()];

    for id in ids {
        let mut targets = columns.remove(id).unwrap();

        // Pivot on a row that still contains this variable and is not already a pivot.
        // If there is none then this variable is free.
        let found = targets.iter().position(|&to| !used[to] && rows[to].contains_key(id));
        let Some(index) = found else {
            columns.insert(id, targets);
            continue;
        };

        targets.swap(0, index);
        let from = targets[0];
        used[from] = true;
        let equation = take(&mut rows[from]);

        let pivot: i32 = equation[id];

        for to in targets.drain(1..) {
            let other = &mut rows[to];
            // Skip rows where the variable has since cancelled out (or duplicate entries).
            let Some(&coefficient) = other.get(id) else { continue };

            other.values_mut().for_each(|v| *v *= pivot);

            for (&column, &this) in &equation {
                let entry = other.entry(column).or_insert_with(|| {
                    // New term, so later columns need to know about this row.
                    if let Some(list) = columns.get_mut(column) {
                        list.push(to);
                    }
                    0
                });
                *entry -= coefficient * this;
            }

            other.retain(|_, v| *v != 0);
            let gcd = other.values().fold(0, |gcd, v| v.abs().gcd(gcd));
            other.values_mut().for_each(|v| *v /= gcd);
        }

        columns.insert(id, targets);
        rows[from] = equation;
    }

    let solve = |id| {
        let equation = &rows[columns[id][0]];
        format!("{},{}", equation[T] / equation[id], equation[U] / equation[id])
    };

    (solve("SHOVEL"), solve("X"))
}

pub fn part1(input: &Input) -> &str {
    &input.0
}

pub fn part2(input: &Input) -> &str {
    &input.1
}
