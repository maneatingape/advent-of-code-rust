//! # Perilous Pier

const DIVISORS: [u8; 8] = [
    0b00000000, 0b00000001, 0b00000011, 0b00000101, 0b00001011, 0b00010001, 0b00100111, 0b01000001,
];

#[inline]
// load up to 8 bytes from the input stream into a u64
fn load_word(input: &[u8]) -> u64 {
    if let Some(word) = input.first_chunk::<8>() {
        u64::from_le_bytes(*word)
    } else {
        let mut tail = [0; 8];
        tail[..input.len()].copy_from_slice(input);
        u64::from_le_bytes(tail)
    }
}

#[inline]
// because each character in the input alphabet roygbv? have their 5th bit set,
// we can test it to see if it is a newline
//
// if a newline occurs in the word, then some bit 8i + 5 is set, so we divide by
// 8 to retrieve i
//
// returns 8 if no newline was found
fn line_len(word: u64) -> usize {
    ((!word & 0x2020_2020_2020_2020).trailing_zeros() >> 3) as usize
}

#[inline]
// transposes an 8x8 bit matrix inside a u64
fn transpose(mut x: u64) -> u64 {
    let t = (x ^ (x >> 7)) & 0x00aa_00aa_00aa_00aa;
    x ^= t ^ (t << 7);

    let t = (x ^ (x >> 14)) & 0x0000_cccc_0000_cccc;
    x ^= t ^ (t << 14);

    let t = (x ^ (x >> 28)) & 0x0000_0000_f0f0_f0f0;
    x ^= t ^ (t << 28);

    x
}

#[inline]
// packs 8 characters into 3 color planes and a known bit mask
//
// in particular, for roygbv, bits 2, 3, and 4 uniquely determine their value,
// and this is the information we wish to extract
fn parse_word(word: u64, n: usize) -> u32 {
    // converts 8 characters into 8 bit planes, each one byte in size
    let x = transpose(word);

    // bit 6 distinguishes roygbv from ? and newline
    let known = ((x >> 48) as u32) & ((1 << n) - 1);

    // bits 2, 3, and 4 are unique for roygbv
    let colors = (x >> 16) as u32;

    // zero all color bits for unknown or characters past the current line
    (colors & (known * 0x010101)) | (known << 24)
}

#[inline]
// checks a 4x8 bit matrix if a conflict arises at distance d
fn conflicts_small(b: u32, d: usize) -> bool {
    let known = b >> 24;

    let diff = b ^ (b >> d);
    let diff = diff | (diff >> 8) | (diff >> 16);

    diff & known & (known >> d) != 0
}

#[inline]
// finds the shortest period in a 4x8 bit matrix representing a short line
//
// checks all periods up to n (the line length) to reduce work, but setting n =
// 8 works globally
//
// uses the fact that if a conflict arises at distance k, and n | k, then n
// cannot be a valid period
fn shortest_period_small(b: u32, n: usize) -> usize {
    // bit p - 1 being set indicates that p cannot be a valid period
    let mut invalid = 0_u8;

    for (d, &divisors) in DIVISORS.iter().enumerate().take(n).skip(1) {
        let mask = 0_u8.wrapping_sub(conflicts_small(b, d) as u8);
        invalid |= divisors & mask;
    }

    // the position of the first 0 indicates the shortest valid period, so we
    // invert and use trailing zeros
    (!invalid).trailing_zeros() as usize + 1
}

#[derive(Clone, Copy, Default)]
// block helps us construct a 4x64 bit matrix for 64x parallelism in part b
//
// it is also the backbone of our long line impl (>8 characters)
struct Block {
    known: u64,
    b0: u64,
    b1: u64,
    b2: u64,
}

impl Block {
    #[inline]
    fn from_small(b: u32) -> Self {
        Self {
            known: (b >> 24) as u64,
            b0: (b as u8) as u64,
            b1: ((b >> 8) as u8) as u64,
            b2: ((b >> 16) as u8) as u64,
        }
    }

    #[inline]
    fn shl(self, r: usize) -> Self {
        Self { known: self.known << r, b0: self.b0 << r, b1: self.b1 << r, b2: self.b2 << r }
    }

    #[inline]
    fn shr(self, r: usize) -> Self {
        Self { known: self.known >> r, b0: self.b0 >> r, b1: self.b1 >> r, b2: self.b2 >> r }
    }

    #[inline]
    fn conflicts(self, other: Self) -> bool {
        let diff = (self.b0 ^ other.b0) | (self.b1 ^ other.b1) | (self.b2 ^ other.b2);

        diff & self.known & other.known != 0
    }

    #[inline]
    fn merge(&mut self, other: Self) {
        self.known |= other.known;
        self.b0 |= other.b0;
        self.b1 |= other.b1;
        self.b2 |= other.b2;
    }
}

// a long line is a collection of blocks
#[derive(Default)]
struct Pattern {
    blocks: Vec<Block>,
    tail: Block,
    len: usize,
}

impl Pattern {
    fn new(capacity: usize) -> Self {
        Self {
            blocks: Vec::with_capacity(capacity.div_ceil(64) + 1),
            tail: Block::default(),
            len: 0,
        }
    }

    fn clear(&mut self) {
        self.blocks.clear();
        self.tail = Block::default();
        self.len = 0;
    }

    #[inline]
    fn append_word(&mut self, b: u32, n: usize) {
        self.append_block(Block::from_small(b), n);
    }

    #[inline]
    fn append_block(&mut self, b: Block, n: usize) {
        let r = self.len % 64;
        self.tail.merge(b.shl(r));

        if r + n >= 64 {
            self.blocks.push(self.tail);
            self.tail = if r + n > 64 { b.shr(64 - r) } else { Block::default() };
        }

        self.len += n;
    }

    #[inline]
    fn append_pattern(&mut self, other: &Self) {
        for &b in &other.blocks {
            self.append_block(b, 64);
        }

        let n = other.len % 64;
        if n != 0 {
            self.append_block(other.tail, n);
        }
    }

    #[inline]
    // merge all chunks in each residue range, checking for known conflicts
    fn valid_period(data: &[Block], high: &[Block], n: usize, p: usize) -> bool {
        // a residue class has entries at r, r + p, r + 2p, etc
        //
        // a residue class can only conflict if at least a 2nd entry exists, which
        // is expressed by the condition r + p < n, so we only need to check r up
        // to n - p
        let end = p.min(n - p);

        let count = end.div_ceil(64).min(data.len());
        for (q, &first) in data[..count].iter().enumerate() {
            let r = q * 64;
            let mask = u64::MAX >> (64 - (p - r).min(64));

            let mut acc = first;
            acc.known &= mask;

            let mut i = r + p;

            while let Some(&hi) = high.get(i / 64) {
                let shift = i % 64;
                let mut b = data[i / 64];
                if shift != 0 {
                    b = b.shr(shift);
                    b.merge(hi.shl(64 - shift));
                }
                b.known &= mask;

                if acc.conflicts(b) {
                    return false;
                }

                acc.merge(b);
                i += p;
            }
        }

        true
    }

    fn shortest_period(&mut self) -> usize {
        if self.len <= 1 {
            return self.len;
        }

        let full_blocks = self.blocks.len();
        if self.len % 64 != 0 {
            self.blocks.push(self.tail);
        }

        // extra zero block for unaligned loads near the end
        self.blocks.push(Block::default());

        let Some((_, data)) = self.blocks.split_last() else {
            unreachable!("the arena has a null terminator");
        };
        let Some((_, high)) = self.blocks.split_first() else {
            unreachable!("the arena has a null terminator");
        };

        let period = (1..self.len)
            .find(|&p| Self::valid_period(data, high, self.len, p))
            .unwrap_or(self.len);

        // remove the tail and null terminator so we can reuse the arena
        self.blocks.truncate(full_blocks);

        period
    }
}

pub fn parse(input: &str) -> (usize, usize) {
    let mut input = input.as_bytes();
    let mut pattern = Pattern::new(input.len());
    let mut line = Pattern::default();
    let mut a = 0;

    while !input.is_empty() {
        let (word, rest) = if let Some((first, rest)) = input.split_first_chunk::<8>() {
            (u64::from_le_bytes(*first), rest)
        } else {
            (load_word(input), &[][..])
        };
        let n = line_len(word);

        let n = if n == 8 && rest.first().is_some_and(|&c| c != b'\n') {
            // reuse the same arena for every long line, regardless of its length
            line.clear();
            line.append_word(parse_word(word, 8), 8);

            for chunk in rest.chunks(8) {
                let word = load_word(chunk);
                let n = line_len(word);

                if n != 0 {
                    line.append_word(parse_word(word, n), n);
                }

                if n < 8 {
                    break;
                }
            }

            a += line.shortest_period();
            pattern.append_pattern(&line);
            line.len
        } else {
            // fast path for short lines
            if n != 0 {
                let b = parse_word(word, n);
                a += shortest_period_small(b, n);
                pattern.append_word(b, n);
            }
            n
        };

        // the final newline is optional
        input = &input[(n + 1).min(input.len())..];
    }

    (a, pattern.shortest_period())
}

pub fn part1(input: &(usize, usize)) -> usize {
    input.0
}

pub fn part2(input: &(usize, usize)) -> usize {
    input.1
}
