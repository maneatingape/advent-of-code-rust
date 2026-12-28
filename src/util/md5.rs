//! MD5 hash algorithm.
//!
//! Computes a 128-bit [MD5 hash](https://en.wikipedia.org/wiki/MD5) for a slice of `u8`.
//! The hash is returned as a tuple of four `u32` values.
//!
//! The slice is modified in place and must be a multiple of 64 bytes long with at least 9 bytes
//! spare for the MD5 padding.
//!
//! To maximize speed, the loop for each of the four rounds used to create the hash is unrolled and
//! all internal utility functions are marked as
//! [`#[inline]`](https://doc.rust-lang.org/reference/attributes/codegen.html#the-inline-attribute).
//!
//! An optional SIMD variant that computes multiple hashes in parallel is also implemented. Both
//! variants share the same code, using the [`Word`] trait to abstract over `u32` and `Simd<u32, N>`.
use std::array::from_fn;
use std::ops::*;

/// State of the hash before the first block.
pub const INITIAL: [u32; 4] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476];

/// Operations needed to compute either a single hash or one hash per SIMD lane.
pub trait Word:
    Copy + BitAnd<Output = Self> + BitOr<Output = Self> + BitXor<Output = Self> + Not<Output = Self>
{
    #[must_use]
    fn splat(n: u32) -> Self;
    #[must_use]
    fn wrapping_add(self, rhs: Self) -> Self;
    #[must_use]
    fn rotate_left(self, n: u32) -> Self;
}

impl Word for u32 {
    #[inline]
    fn splat(n: u32) -> Self {
        n
    }

    #[inline]
    fn wrapping_add(self, rhs: Self) -> Self {
        self.wrapping_add(rhs)
    }

    #[inline]
    fn rotate_left(self, n: u32) -> Self {
        self.rotate_left(n)
    }
}

#[inline]
#[must_use]
pub fn hash_fixed(buffer: &mut [u8; 64], size: usize) -> [u32; 4] {
    let end = buffer.len() - 8;
    let bits = size * 8;

    buffer[size] = 0x80;
    buffer[end..].copy_from_slice(&bits.to_le_bytes());

    let (blocks, _) = buffer.as_chunks();
    blocks.iter().fold(INITIAL, |state, block| compress(state, to_words(block))).map(u32::to_be)
}

/// Splits a block of 64 bytes into its 16 little-endian words.
#[inline]
#[must_use]
pub fn to_words(block: &[u8; 64]) -> [u32; 16] {
    let (words, _) = block.as_chunks();
    from_fn(|i| u32::from_le_bytes(words[i]))
}

/// Adds a single block, split into its 16 little-endian words, to the state.
#[inline]
#[must_use]
pub fn compress<T: Word>(state: [T; 4], m: [T; 16]) -> [T; 4] {
    let [a0, b0, c0, d0] = state;
    let [mut a, mut b, mut c, mut d] = state;

    a = round1(a, b, c, d, m[0], 7, 0xd76aa478);
    d = round1(d, a, b, c, m[1], 12, 0xe8c7b756);
    c = round1(c, d, a, b, m[2], 17, 0x242070db);
    b = round1(b, c, d, a, m[3], 22, 0xc1bdceee);
    a = round1(a, b, c, d, m[4], 7, 0xf57c0faf);
    d = round1(d, a, b, c, m[5], 12, 0x4787c62a);
    c = round1(c, d, a, b, m[6], 17, 0xa8304613);
    b = round1(b, c, d, a, m[7], 22, 0xfd469501);
    a = round1(a, b, c, d, m[8], 7, 0x698098d8);
    d = round1(d, a, b, c, m[9], 12, 0x8b44f7af);
    c = round1(c, d, a, b, m[10], 17, 0xffff5bb1);
    b = round1(b, c, d, a, m[11], 22, 0x895cd7be);
    a = round1(a, b, c, d, m[12], 7, 0x6b901122);
    d = round1(d, a, b, c, m[13], 12, 0xfd987193);
    c = round1(c, d, a, b, m[14], 17, 0xa679438e);
    b = round1(b, c, d, a, m[15], 22, 0x49b40821);

    a = round2(a, b, c, d, m[1], 5, 0xf61e2562);
    d = round2(d, a, b, c, m[6], 9, 0xc040b340);
    c = round2(c, d, a, b, m[11], 14, 0x265e5a51);
    b = round2(b, c, d, a, m[0], 20, 0xe9b6c7aa);
    a = round2(a, b, c, d, m[5], 5, 0xd62f105d);
    d = round2(d, a, b, c, m[10], 9, 0x02441453);
    c = round2(c, d, a, b, m[15], 14, 0xd8a1e681);
    b = round2(b, c, d, a, m[4], 20, 0xe7d3fbc8);
    a = round2(a, b, c, d, m[9], 5, 0x21e1cde6);
    d = round2(d, a, b, c, m[14], 9, 0xc33707d6);
    c = round2(c, d, a, b, m[3], 14, 0xf4d50d87);
    b = round2(b, c, d, a, m[8], 20, 0x455a14ed);
    a = round2(a, b, c, d, m[13], 5, 0xa9e3e905);
    d = round2(d, a, b, c, m[2], 9, 0xfcefa3f8);
    c = round2(c, d, a, b, m[7], 14, 0x676f02d9);
    b = round2(b, c, d, a, m[12], 20, 0x8d2a4c8a);

    a = round3(a, b, c, d, m[5], 4, 0xfffa3942);
    d = round3(d, a, b, c, m[8], 11, 0x8771f681);
    c = round3(c, d, a, b, m[11], 16, 0x6d9d6122);
    b = round3(b, c, d, a, m[14], 23, 0xfde5380c);
    a = round3(a, b, c, d, m[1], 4, 0xa4beea44);
    d = round3(d, a, b, c, m[4], 11, 0x4bdecfa9);
    c = round3(c, d, a, b, m[7], 16, 0xf6bb4b60);
    b = round3(b, c, d, a, m[10], 23, 0xbebfbc70);
    a = round3(a, b, c, d, m[13], 4, 0x289b7ec6);
    d = round3(d, a, b, c, m[0], 11, 0xeaa127fa);
    c = round3(c, d, a, b, m[3], 16, 0xd4ef3085);
    b = round3(b, c, d, a, m[6], 23, 0x04881d05);
    a = round3(a, b, c, d, m[9], 4, 0xd9d4d039);
    d = round3(d, a, b, c, m[12], 11, 0xe6db99e5);
    c = round3(c, d, a, b, m[15], 16, 0x1fa27cf8);
    b = round3(b, c, d, a, m[2], 23, 0xc4ac5665);

    a = round4(a, b, c, d, m[0], 6, 0xf4292244);
    d = round4(d, a, b, c, m[7], 10, 0x432aff97);
    c = round4(c, d, a, b, m[14], 15, 0xab9423a7);
    b = round4(b, c, d, a, m[5], 21, 0xfc93a039);
    a = round4(a, b, c, d, m[12], 6, 0x655b59c3);
    d = round4(d, a, b, c, m[3], 10, 0x8f0ccc92);
    c = round4(c, d, a, b, m[10], 15, 0xffeff47d);
    b = round4(b, c, d, a, m[1], 21, 0x85845dd1);
    a = round4(a, b, c, d, m[8], 6, 0x6fa87e4f);
    d = round4(d, a, b, c, m[15], 10, 0xfe2ce6e0);
    c = round4(c, d, a, b, m[6], 15, 0xa3014314);
    b = round4(b, c, d, a, m[13], 21, 0x4e0811a1);
    a = round4(a, b, c, d, m[4], 6, 0xf7537e82);
    d = round4(d, a, b, c, m[11], 10, 0xbd3af235);
    c = round4(c, d, a, b, m[2], 15, 0x2ad7d2bb);
    b = round4(b, c, d, a, m[9], 21, 0xeb86d391);

    [a0.wrapping_add(a), b0.wrapping_add(b), c0.wrapping_add(c), d0.wrapping_add(d)]
}

#[inline]
fn round1<T: Word>(a: T, b: T, c: T, d: T, m: T, s: u32, k: u32) -> T {
    let f = d ^ (b & (c ^ d));
    common(f, a, b, m, s, k)
}

#[inline]
fn round2<T: Word>(a: T, b: T, c: T, d: T, m: T, s: u32, k: u32) -> T {
    let f = c ^ (d & (b ^ c));
    common(f, a, b, m, s, k)
}

#[inline]
fn round3<T: Word>(a: T, b: T, c: T, d: T, m: T, s: u32, k: u32) -> T {
    let f = b ^ c ^ d;
    common(f, a, b, m, s, k)
}

#[inline]
fn round4<T: Word>(a: T, b: T, c: T, d: T, m: T, s: u32, k: u32) -> T {
    let f = !(c ^ (d & !b));
    common(f, a, b, m, s, k)
}

#[inline]
fn common<T: Word>(f: T, a: T, b: T, m: T, s: u32, k: u32) -> T {
    f.wrapping_add(a).wrapping_add(T::splat(k)).wrapping_add(m).rotate_left(s).wrapping_add(b)
}

#[cfg(feature = "simd")]
pub mod simd {
    use std::array::from_fn;
    use std::simd::prelude::*;

    use super::*;

    impl<const N: usize> Word for Simd<u32, N> {
        #[inline]
        fn splat(n: u32) -> Self {
            Self::splat(n)
        }

        #[inline]
        fn wrapping_add(self, rhs: Self) -> Self {
            self + rhs
        }

        #[inline]
        fn rotate_left(self, n: u32) -> Self {
            (self << n) | (self >> (32 - n))
        }
    }

    #[inline]
    #[must_use]
    pub fn hash_fixed<const N: usize>(buffers: &[[u8; 64]; N], size: usize) -> [Simd<u32, N>; 4] {
        hash_words(from_fn(|i| to_words(buffers, 4 * i, size)), size)
    }

    /// Hashes a single block of `size` bytes that is already split into its 16 little-endian
    /// words. Bytes after the message must be zero, as the padding bit and length are added here.
    #[inline]
    #[must_use]
    pub fn hash_words<const N: usize>(mut m: [Simd<u32, N>; 16], size: usize) -> [Simd<u32, N>; 4] {
        // Assume all buffers are the same size.
        m[size / 4] |= Simd::splat(0x80 << (8 * (size % 4)));
        m[14] = Simd::splat(size as u32 * 8);

        compress(INITIAL.map(Simd::splat), m).map(SimdUint::swap_bytes)
    }

    #[inline]
    fn to_words<const N: usize>(buffers: &[[u8; 64]; N], i: usize, size: usize) -> Simd<u32, N> {
        if i > size {
            Simd::splat(0)
        } else {
            Simd::from_array(from_fn(|lane| {
                let slice = &buffers[lane][i..i + 4];
                u32::from_le_bytes(slice.try_into().unwrap())
            }))
        }
    }
}
