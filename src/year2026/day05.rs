//! # Rhythmic Factory
use crate::util::parse::*;

pub enum Button {
    Digit(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Button {
    fn new(slice: &[u8]) -> Self {
        match slice[1..] {
            [a, b']'] => Self::Digit(a.to_decimal()),
            [b'*', a, _] => Self::Multiply(a.to_decimal()),
            [b'/', a, _] => Self::Divide(a.to_decimal()),
            [a, b'-', _, b, _] => Self::Replace(a.to_decimal(), b.to_decimal()),
            [b'o', ..] => Self::Octal,
            [b'b', ..] => Self::Backspace,
            _ => unreachable!(),
        }
    }

    fn press(&self, n: usize) -> usize {
        match *self {
            Self::Digit(a) => 10 * n + a,
            Self::Multiply(a) => n * a,
            Self::Divide(a) => n / a,
            Self::Replace(a, b) => replace(n, a, b),
            Self::Octal => octal(n),
            Self::Backspace => n / 10,
        }
    }
}

pub fn parse(input: &str) -> Vec<Button> {
    input.trim().as_bytes().split(|&b| b == b' ').map(Button::new).collect()
}

pub fn part1(input: &[Button]) -> usize {
    solve(input, |_, presses| presses < 3)
}

pub fn part2(input: &[Button]) -> usize {
    solve(input, |number, _| number < 10_000)
}

fn solve(buttons: &[Button], allowed: fn(usize, usize) -> bool) -> usize {
    let mut todo = vec![(0, 0); 10_001];
    let mut seen = vec![false; 10_001];
    let mut head = 0;
    let mut tail = 1;

    seen[0] = true;

    while head < tail {
        let (number, presses) = todo[head];
        head += 1;

        for button in buttons {
            let next = button.press(number).min(10_000);
            let keep = allowed(next, presses) && !seen[next];
            todo[tail] = (next, presses + 1);
            tail += usize::from(keep);
            seen[next] |= keep;
        }
    }

    seen.iter().zip(0..).filter_map(|(v, n)| v.then_some(n)).sum()
}

fn octal(mut n: usize) -> usize {
    let mut to = 0;
    let mut exp = 1;

    while n > 0 {
        to += exp * (n % 8);
        n /= 8;
        exp *= 10;
    }

    to
}

fn replace(mut n: usize, a: usize, b: usize) -> usize {
    let mut to = 0;
    let mut exp = 1;

    while n > 0 || exp == 1 {
        let digit = n % 10;
        to += exp * if digit == a { b } else { digit };
        n /= 10;
        exp *= 10;
    }

    to
}
