// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The lengths of a set of keys, as the model of the dictionary's passes takes them
//! (`build::hashed_least`): their count and bytes by bit length, so that the bytes of
//! the longest keys a pass can receive are bounded whatever their order. A
//! [`KeySketch`] gives them for the distinct keys of a whole input, as it is read.

use everygraph_core::widen;

use super::build::above;

/// A key of `len` bytes is counted in bin `bit length of len`: 0 to 17 (65,536 bytes).
const BINS: usize = 18;

/// The keys of one bin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Bin {
    keys: u64,
    bytes: u64,
    longest: u64,
}

/// The lengths of a set of keys, normalized.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct KeyLengths {
    bins: [Bin; BINS],
}

fn bin(len: u64) -> usize {
    usize::try_from(u64::BITS - len.leading_zeros())
        .unwrap_or(BINS - 1)
        .min(BINS - 1)
}

/// `value × num / den`, rounded up.
fn ratio(value: u64, num: u64, den: u64) -> u64 {
    let r = (u128::from(value) * u128::from(num)).div_ceil(u128::from(den.max(1)));
    u64::try_from(r).unwrap_or(u64::MAX)
}

impl KeyLengths {
    /// `keys` keys of `len` bytes each.
    pub(crate) fn uniform(keys: u64, len: u64) -> Self {
        let mut lengths = Self::default();
        if keys > 0 {
            lengths.bins[bin(len)] = Bin {
                keys,
                bytes: keys * len,
                longest: len,
            };
        }
        lengths
    }

    /// Counts a key of `len` bytes.
    pub(crate) fn add(&mut self, len: u64) {
        let b = &mut self.bins[bin(len)];
        b.keys += 1;
        b.bytes += len;
        b.longest = b.longest.max(len);
    }

    /// Counts the keys of `other` too.
    pub(crate) fn merge(&mut self, other: &Self) {
        for (b, o) in self.bins.iter_mut().zip(&other.bins) {
            b.keys += o.keys;
            b.bytes += o.bytes;
            b.longest = b.longest.max(o.longest);
        }
    }

    pub(crate) fn keys(&self) -> u64 {
        self.bins.iter().map(|b| b.keys).sum()
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.bins.iter().map(|b| b.bytes).sum()
    }

    /// Bytes of a key on average, rounded up.
    pub(crate) fn mean(&self) -> u64 {
        self.bytes().div_ceil(self.keys().max(1))
    }

    /// The most bytes `m` of the keys hold: those of the `m` longest.
    pub(crate) fn longest(&self, m: u64) -> u64 {
        let mut left = m;
        let mut bytes = 0;
        for b in self.bins.iter().rev() {
            if left == 0 {
                break;
            }
            let taken = left.min(b.keys);
            bytes += if taken == b.keys {
                b.bytes
            } else {
                (taken * b.longest).min(b.bytes)
            };
            left -= taken;
        }
        bytes
    }

    /// These lengths for `keys` keys: each bin's keys and bytes in proportion.
    pub(crate) fn scaled(&self, keys: u64) -> Self {
        let n = self.keys();
        let mut out = *self;
        if n == 0 || n == keys {
            return out;
        }
        for b in &mut out.bins {
            b.keys = ratio(b.keys, keys, n);
            b.bytes = ratio(b.bytes, keys, n);
        }
        out
    }

    /// These lengths with every key of at least `len` bytes.
    pub(crate) fn at_least(&self, len: u64) -> Self {
        let mut out = Self::default();
        for (i, b) in self.bins.iter().enumerate().filter(|(_, b)| b.keys > 0) {
            if b.longest < len {
                out.merge(&Self::uniform(b.keys, len));
            } else {
                // Each key of the bin is at least its lowest length, `2^(i - 1)`.
                let lowest = (1_u64 << i) >> 1;
                let raised = b.keys * len.saturating_sub(lowest);
                let mut one = Self::default();
                one.bins[i] = Bin {
                    bytes: b.bytes + raised,
                    ..*b
                };
                out.merge(&one);
            }
        }
        out
    }

    /// The keys and the bytes of a share of the keys, each in it with probability
    /// `1 / d` (by its hash), four standard deviations above their mean: the bytes have
    /// a variance of at most `Σ len² (1/d) (1 − 1/d)`, and at most the longest keys of
    /// that count.
    pub(crate) fn share(&self, d: u64) -> (u64, u64) {
        let (n, total) = (self.keys(), self.bytes());
        if d <= 1 {
            return (n, total);
        }
        let keys = above(n / d).min(n);
        let squares: u128 = self
            .bins
            .iter()
            .map(|b| u128::from(b.bytes) * u128::from(b.longest))
            .sum();
        let deviation = u64::try_from((squares * u128::from(d - 1)).isqrt() / u128::from(d) + 1)
            .unwrap_or(u64::MAX);
        let bytes = total
            .div_ceil(d)
            .saturating_add(deviation.saturating_mul(4))
            .saturating_add(self.longest(4));
        (keys, bytes.min(self.longest(keys)))
    }
}

/// Keys a [`KeySketch`] keeps: the distinct keys of the smallest hashes.
const SKETCH_KEYS: usize = 4096;
/// The low bits of a sketch's entry that hold the key's length.
const LENGTH: u64 = (1 << 17) - 1;
/// What a [`KeySketch`] holds.
pub(crate) const SKETCH_BYTES: u64 = (SKETCH_KEYS * 8) as u64;

/// The distinct keys of an input as it is read, and their lengths: the
/// [`SKETCH_KEYS`] keys of the smallest hashes (a "k minimum values" sketch, Bar-Yossef et
/// al., 2002), each a hash with its length in its low bits, and the longest key of each
/// bin. What it gives depends on the keys alone, not on how they are spread over the
/// sketches merged, nor on their order: the same at any thread count and any budget.
#[derive(Clone, Debug, Default)]
pub(crate) struct KeySketch {
    /// Sorted, distinct, at most [`SKETCH_KEYS`].
    entries: Vec<u64>,
    longest: [u64; BINS],
    /// The bins any key fell in, one bit each.
    seen: u32,
}

impl KeySketch {
    /// An empty sketch, with room for every entry it keeps.
    pub(crate) fn new() -> Self {
        Self {
            entries: Vec::with_capacity(SKETCH_KEYS),
            ..Self::default()
        }
    }

    /// The entries it has room for.
    pub(crate) fn capacity(&self) -> usize {
        self.entries.capacity()
    }

    /// Counts a key of hash `hash` and `len` bytes.
    pub(crate) fn add(&mut self, hash: u64, len: u64) {
        let b = bin(len);
        self.longest[b] = self.longest[b].max(len);
        self.seen |= 1 << b;
        let entry = hash & !LENGTH | len.min(LENGTH);
        if self.entries.len() == SKETCH_KEYS && self.entries.last().is_some_and(|&l| entry >= l) {
            return;
        }
        if let Err(at) = self.entries.binary_search(&entry) {
            if self.entries.len() == SKETCH_KEYS {
                self.entries.pop();
            }
            self.entries.insert(at, entry);
        }
    }

    /// Counts the keys of `other` too, through `spare`, a buffer as large as a sketch.
    pub(crate) fn merge(&mut self, other: &Self, spare: &mut Vec<u64>) {
        spare.clear();
        let (mut a, mut b) = (
            self.entries.iter().peekable(),
            other.entries.iter().peekable(),
        );
        while spare.len() < SKETCH_KEYS {
            let next = match (a.peek(), b.peek()) {
                (Some(&&x), Some(&&y)) if x <= y => {
                    if x == y {
                        b.next();
                    }
                    a.next();
                    x
                }
                (_, Some(&&y)) => {
                    b.next();
                    y
                }
                (Some(&&x), None) => {
                    a.next();
                    x
                }
                (None, None) => break,
            };
            spare.push(next);
        }
        std::mem::swap(&mut self.entries, spare);
        for (l, o) in self.longest.iter_mut().zip(other.longest) {
            *l = (*l).max(o);
        }
        self.seen |= other.seen;
    }

    /// The distinct keys counted and their lengths: exact when the sketch kept all of
    /// them; else a bound, four standard deviations above. The count then follows from
    /// the largest hash kept, `(k + 4 √k + 4) · 2^64 / h_k`, and the keys of each bin
    /// from those kept in it, four standard deviations above their share; their bytes
    /// are as many keys of the mean length kept in the bin, at most of its longest key.
    pub(crate) fn distinct(&self) -> (u64, KeyLengths) {
        let mut kept = KeyLengths::default();
        for &e in &self.entries {
            kept.add(e & LENGTH);
        }
        let Some(&last) = self.entries.get(SKETCH_KEYS - 1) else {
            return (widen(self.entries.len()), kept);
        };
        let k = widen(SKETCH_KEYS);
        let keys =
            u64::try_from((u128::from(above(k)) << 64) / u128::from((last & !LENGTH).max(1)))
                .unwrap_or(u64::MAX);
        let mut lengths = KeyLengths::default();
        for (i, (b, k_bin)) in lengths.bins.iter_mut().zip(kept.bins).enumerate() {
            if self.seen & (1 << i) == 0 {
                continue;
            }
            let longest = self.longest[i];
            let count = ratio(keys, above(k_bin.keys), k).min(keys);
            let bytes = if k_bin.keys > 0 {
                ratio(k_bin.bytes, count, k_bin.keys)
            } else {
                u64::MAX
            };
            *b = Bin {
                keys: count,
                bytes: bytes.min(count.saturating_mul(longest)),
                longest,
            };
        }
        (keys, lengths)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_longest_keys_bound_any_choice_of_that_many() {
        let mut lengths = KeyLengths::default();
        for len in [3, 5, 7, 500, 501, 9] {
            lengths.add(len);
        }
        assert_eq!(lengths.longest(2), 1001);
        assert_eq!(lengths.longest(3), 1001 + 9);
        assert_eq!(lengths.longest(6), lengths.bytes());
        assert_eq!(lengths.longest(60), lengths.bytes());
        // Within a bin, the longest key bounds the others.
        assert_eq!(lengths.longest(4), 1001 + 9 + 7);
    }

    #[test]
    fn a_share_of_keys_of_one_length_is_the_count_above_its_mean() {
        let lengths = KeyLengths::uniform(1 << 20, 8);
        let (keys, bytes) = lengths.share(1 << 10);
        assert_eq!(keys, above(1 << 10));
        // 8 × (1024 + 4 √1024 + 4), within the rounding of the deviation.
        assert!((8 * above(1 << 10)..8 * above(1 << 10) + 16).contains(&bytes));
        assert_eq!(lengths.share(1), (1 << 20, 8 << 20));
    }

    /// A hash for key `i`: the splitmix64 finalizer.
    fn hash(i: u64) -> u64 {
        let mut z = i.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A sketch bounds the distinct keys of any input and their lengths, whatever the
    /// sketches its keys were spread over and however often each is seen: the count, the
    /// keys of each bin and the bytes of the longest keys are at least the input's, and
    /// exact while it keeps every key; the count is at most 15 % above. Inputs: a few
    /// short keys; many, with a few hundred keys of 500 bytes among them, also first, the
    /// order a phase-C bucket may take them in.
    #[test]
    fn a_sketch_bounds_the_distinct_keys_and_their_lengths() {
        for (n, long) in [
            (1_000, 0),
            (4_096, 300),
            (5_000, 300),
            (60_000, 300),
            (300_000, 700),
        ] {
            let len = |i: u64| if i < long { 500 } else { 6 + i % 9 };
            let mut exact = KeyLengths::default();
            for i in 0..n {
                exact.add(len(i));
            }
            // Spread over four sketches, each key seen once or twice.
            let mut parts = [(); 4].map(|()| KeySketch::new());
            for i in (0..n).chain((0..n).step_by(3)) {
                parts[usize::try_from(i * 7 % 4).unwrap()].add(hash(i), len(i));
            }
            let mut sketch = KeySketch::new();
            let mut spare = Vec::with_capacity(SKETCH_KEYS);
            for part in parts.iter().rev() {
                sketch.merge(part, &mut spare);
            }
            let (keys, lengths) = sketch.distinct();
            if n < widen(SKETCH_KEYS) {
                assert_eq!((keys, lengths), (n, exact), "{n} keys");
                continue;
            }
            assert!((n..=n + n * 15 / 100).contains(&keys), "{n} keys: {keys}");
            for (b, e) in lengths.bins.iter().zip(&exact.bins) {
                assert!(
                    b.keys >= e.keys && b.longest == e.longest,
                    "{n} keys: {b:?} {e:?}"
                );
            }
            for m in [1, long, long + 1, n / 1_000, n / 10] {
                assert!(
                    lengths.longest(m) >= exact.longest(m),
                    "{n} keys, {m} longest"
                );
            }
        }
    }

    #[test]
    fn keys_raised_to_a_length_hold_at_least_it() {
        let mut lengths = KeyLengths::default();
        for len in [2, 3, 7, 8, 12, 40] {
            lengths.add(len);
        }
        let raised = lengths.at_least(8);
        assert_eq!(raised.keys(), 6);
        assert_eq!(raised.bytes(), 3 * 8 + 8 + 12 + 40);
        assert_eq!(lengths.scaled(12).keys(), 12);
        assert_eq!(lengths.scaled(12).bytes(), 2 * lengths.bytes());
    }
}
