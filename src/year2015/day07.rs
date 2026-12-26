//! # Some Assembly Required
//!
//! To obtain the result we recursively compute the inputs starting at gate `a` and working
//! backward. To make things faster we memoize the result of each wire in a cache, so that each
//! wire is computed at most once.
//!
//! For part two we pre-seed the value of `b` in the cache with the result from part one then
//! re-run the same process.
use self::Gate::*;
use crate::util::parse::*;

type Input = (u32, u32);

#[derive(Clone, Copy)]
enum Gate {
    Constant(u32),
    Wire(usize),
    Not(usize),
    Bit(usize),
    And(usize, usize),
    Or(usize, usize),
    LeftShift(usize, u32),
    RightShift(usize, u32),
}

pub fn parse(input: &str) -> Input {
    let mut tokens = input.split_ascii_whitespace();
    let mut circuit = vec![Constant(0); 729];

    while let (Some(first), Some(second)) = (tokens.next(), tokens.next()) {
        let mut third = || tokens.next().unwrap();
        let gate = match (first, second) {
            ("NOT", _) => Not(to_index(second)),
            ("1", "AND") => Bit(to_index(third())),
            (_, "AND") => And(to_index(first), to_index(third())),
            (_, "OR") => Or(to_index(first), to_index(third())),
            (_, "LSHIFT") => LeftShift(to_index(first), third().unsigned()),
            (_, "RSHIFT") => RightShift(to_index(first), third().unsigned()),
            _ if first.as_bytes()[0].is_ascii_digit() => Constant(first.unsigned()),
            _ => Wire(to_index(first)),
        };

        // The arrow is already consumed for constants and wires.
        let wire = tokens.find(|&token| token != "->").unwrap();
        circuit[to_index(wire)] = gate;
    }

    let mut cache = vec![u32::MAX; 729];
    let part_one = signal(&circuit, &mut cache, to_index("a"));

    cache.fill(u32::MAX);
    cache[to_index("b")] = part_one;
    let part_two = signal(&circuit, &mut cache, to_index("a"));

    (part_one, part_two)
}

pub fn part1(input: &Input) -> u32 {
    input.0
}

pub fn part2(input: &Input) -> u32 {
    input.1
}

fn signal(circuit: &[Gate], cache: &mut [u32], key: usize) -> u32 {
    if cache[key] == u32::MAX {
        cache[key] = match circuit[key] {
            Constant(c) => c,
            Wire(w) => signal(circuit, cache, w),
            Not(w) => 0xffff & !signal(circuit, cache, w),
            Bit(r) => 1 & signal(circuit, cache, r),
            And(l, r) => signal(circuit, cache, l) & signal(circuit, cache, r),
            Or(l, r) => signal(circuit, cache, l) | signal(circuit, cache, r),
            LeftShift(w, n) => 0xffff & (signal(circuit, cache, w) << n),
            RightShift(w, n) => signal(circuit, cache, w) >> n,
        };
    }

    cache[key]
}

/// Convert a one or two character string to an index.
fn to_index(s: &str) -> usize {
    s.bytes().fold(0, |acc, b| 27 * acc + usize::from(b - b'a' + 1))
}
