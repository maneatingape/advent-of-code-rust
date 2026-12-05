//! # Rhythmic Factory
use crate::util::parse::*;

type Input = Vec<Vec<i16>>;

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

fn bfs(buttons: &Input, limit: usize) -> usize {
    let mut numbers = vec![0; 10_001];
    let mut seen = [false; 10_001];
    let mut head = 0;
    let mut tail = 1;
    let mut round = 0;

    seen[0] = true;
    seen[10_000] = true;

    while head < tail && round < limit {
        let (current, next) = numbers.split_at_mut(tail);
        let todo = &current[head..];
        let mut added = 0;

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

fn fill(f: impl Fn(i16) -> i16) -> Vec<i16> {
    (0..10_000).map(f).collect()
}

fn octal(n: i16) -> i16 {
    let d0 = n % 8;
    let d1 = (n / 8) % 8;
    let d2 = (n / 64) % 8;
    let d3 = (n / 512) % 8;
    let d4 = (n / 4096) % 8;

    10_000 * d4 + 1_000 * d3 + 100 * d2 + 10 * d1 + d0
}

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
