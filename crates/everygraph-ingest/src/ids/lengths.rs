// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The lengths of a set of keys, as the model of the dictionary's passes takes them
//! (`build::hashed_least`): their count and bytes by bit length, so that the bytes of
//! the longest keys a pass can receive are bounded whatever their order.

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
