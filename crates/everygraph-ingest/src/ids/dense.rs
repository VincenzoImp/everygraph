// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Dense integer keys: the set of keys in `0..2^32` seen while the input is read, and the
//! rank directory that turns it into a dictionary (the dense id of a key is the number of
//! keys below it).
//!
//! The set holds each range of 2^16 keys in a container of its own, as a Roaring bitmap
//! does (Chambi, Lemire et al. 2016; the bitmap of Lucene, Spark and Druid): a sorted
//! array of the keys' low 16 bits while it has at most 1,024 of them, a bitmap of 8 KiB
//! above. A container becomes a bitmap where its keys are as dense as the dense rule
//! asks of a dictionary (one key in 64): keys that dense are set without a lock, in the
//! 8 bytes a key their rank bitmap takes at the most, and sparser ones take 2 to 2.5
//! bytes a key and 32 a container, wherever they fall. What the set holds follows from
//! its keys alone ([`DenseBits::bytes_holding`], [`DenseBits::bytes_at_most`]).

use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use everygraph_core::{MemoryAccountant, widen};

use super::DictionaryError;
use super::hash::index;
use super::scratch::Reservation;

/// Bits of a key that choose its place in its container.
const CONTAINER_BITS: u32 = 16;
const WORDS: usize = 1 << (CONTAINER_BITS - 6);
const CONTAINERS: usize = 1 << (32 - CONTAINER_BITS);
/// The containers are made in groups of this many (2^22 keys), a group when first
/// touched: keys in a narrow range take a narrow table.
const GROUP: usize = 64;
/// The most keys a container holds as an array: one in 64 of its range.
const ARRAY_KEYS: usize = WORDS;
/// What the allocator adds to a block at the most: its header, and its size rounded up
/// to 16 bytes.
const BLOCK: u64 = 16;
const BITMAP_BYTES: u64 = (WORDS * 8) as u64 + BLOCK;
const GROUP_BYTES: u64 = size_of::<Group>() as u64 + BLOCK;
/// Bytes of the largest array.
const ARRAY_BYTES: u64 = (2 * ARRAY_KEYS) as u64 + BLOCK;
/// What the set holds before any key: the table of its groups, and room for the one
/// array that is being replaced by a larger block ([`DenseBits::set`]).
const EMPTY: u64 =
    (CONTAINERS / GROUP * size_of::<OnceLock<Box<Group>>>()) as u64 + BLOCK + ARRAY_BYTES;

pub(super) const PURPOSE: &str = "id dictionary dense bitmap";

type Bitmap = [AtomicU64; WORDS];

/// The keys of one range of 2^16: in `array`, sorted, until `bitmap` is made.
#[derive(Default)]
struct Container {
    bitmap: OnceLock<Box<Bitmap>>,
    array: Mutex<Vec<u16>>,
}

struct Group([Container; GROUP]);

/// The keys a container holds, as it holds them.
enum Keys<'s> {
    Array(MutexGuard<'s, Vec<u16>>),
    Bitmap(&'s Bitmap),
}

/// The set of keys seen, shared by every reader thread.
pub(crate) struct DenseBits<'a> {
    groups: Vec<OnceLock<Box<Group>>>,
    /// What the set holds. A block is made, or replaced by a larger one, under this
    /// lock: one at a time.
    held: Mutex<Reservation<'a>>,
}

impl std::fmt::Debug for DenseBits<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DenseBits").finish_non_exhaustive()
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn set_bit(bitmap: &Bitmap, low: usize) {
    bitmap[low >> 6].fetch_or(1 << (low & 63), Ordering::Relaxed);
}

/// The entries an array of `keys` keys has room for: `keys` rounded up to 5 to 8 times
/// a power of two, 8 at the least, so less than a quarter above `keys` beyond 8.
fn array_room(keys: usize) -> usize {
    let shift = (usize::BITS - keys.saturating_sub(1).leading_zeros()).saturating_sub(3);
    ((keys.saturating_sub(1) >> shift) + 1).max(8 >> shift) << shift
}

/// Bytes a container of `keys` keys holds.
fn container_bytes(keys: usize) -> u64 {
    match keys {
        0 => 0,
        1..=ARRAY_KEYS => widen(2 * array_room(keys)) + BLOCK,
        _ => BITMAP_BYTES,
    }
}

impl<'a> DenseBits<'a> {
    /// An empty set.
    pub(crate) fn new(accountant: &'a dyn MemoryAccountant) -> Result<Self, DictionaryError> {
        let held = Mutex::new(Reservation::new(accountant, PURPOSE, EMPTY)?);
        Ok(Self {
            groups: (0..CONTAINERS / GROUP).map(|_| OnceLock::new()).collect(),
            held,
        })
    }

    /// Marks `key` as present.
    ///
    /// # Errors
    ///
    /// [`DictionaryError::Budget`], for [`PURPOSE`], when the budget does not hold the
    /// block the key needs; the set keeps the keys it has.
    pub(crate) fn set(&self, key: u32) -> Result<(), DictionaryError> {
        let at = index(u64::from(key));
        let (number, low) = (at >> CONTAINER_BITS, at & ((1 << CONTAINER_BITS) - 1));
        let group = &self.groups[number / GROUP];
        let group = match group.get() {
            Some(group) => group,
            None => {
                let mut held = lock(&self.held);
                if group.get().is_none() {
                    held.grow(GROUP_BYTES)?;
                }
                group.get_or_init(|| Box::new(Group(std::array::from_fn(|_| Container::default()))))
            }
        };
        let container = &group.0[number % GROUP];
        if let Some(bitmap) = container.bitmap.get() {
            set_bit(bitmap, low);
            return Ok(());
        }
        let mut array = lock(&container.array);
        if let Some(bitmap) = container.bitmap.get() {
            set_bit(bitmap, low);
            return Ok(());
        }
        let entry = u16::try_from(low).expect("below 2^16");
        let Err(place) = array.binary_search(&entry) else {
            return Ok(());
        };
        let keys = array.len();
        let more = container_bytes(keys + 1) - container_bytes(keys);
        if keys < ARRAY_KEYS {
            if more > 0 {
                let mut held = lock(&self.held);
                held.grow(more)?;
                array.reserve_exact(array_room(keys + 1) - keys);
            }
            array.insert(place, entry);
            return Ok(());
        }
        // A full array becomes a bitmap.
        let mut held = lock(&self.held);
        held.grow(more)?;
        let bitmap: Box<[AtomicU64]> = (0..WORDS).map(|_| AtomicU64::new(0)).collect();
        let bitmap: Box<Bitmap> = bitmap.try_into().expect("of `WORDS` words");
        for &k in array.iter().chain([&entry]) {
            set_bit(&bitmap, usize::from(k));
        }
        let made = container.bitmap.set(bitmap);
        debug_assert!(made.is_ok(), "made once, under the array's lock");
        *array = Vec::new();
        Ok(())
    }

    /// Bytes the set holds.
    pub(crate) fn bytes(&self) -> u64 {
        lock(&self.held).bytes()
    }

    /// Bytes the set of some keys holds, whatever the order they were set in, from the
    /// number of each container that holds keys, in increasing order, and its keys.
    pub(crate) fn bytes_holding(containers: impl IntoIterator<Item = (usize, usize)>) -> u64 {
        let mut group = None;
        let mut bytes = EMPTY;
        for (number, keys) in containers {
            if keys > 0 && group.replace(number / GROUP) != Some(number / GROUP) {
                bytes += GROUP_BYTES;
            }
            bytes += container_bytes(keys);
        }
        bytes
    }

    /// The most the set of `keys` keys holds, the largest `largest`: every group and
    /// container it can touch, a container 32 bytes with its first key and, for each key
    /// more, what each of the keys that make it a bitmap adds, 8 bytes, up to a bitmap.
    /// That bounds [`container_bytes`] and is concave, so keys spread evenly take the
    /// most.
    pub(crate) fn bytes_at_most(keys: u64, largest: u32) -> u64 {
        let touched = |bits: u32| keys.min(u64::from(largest >> bits) + 1);
        let groups = touched(CONTAINER_BITS + GROUP.trailing_zeros());
        let containers = touched(CONTAINER_BITS);
        let more = (keys - containers)
            .saturating_mul(BITMAP_BYTES - 2 * BLOCK)
            .div_ceil(widen(ARRAY_KEYS));
        let held = (2 * BLOCK * containers).saturating_add(more);
        EMPTY + groups * GROUP_BYTES + held.min(containers * BITMAP_BYTES)
    }

    /// The words of the containers up to the one of `max`: [`word_len`](Self::word_len)
    /// when `max` is the largest key set.
    pub(crate) fn words_through(max: u32) -> usize {
        (index(u64::from(max >> CONTAINER_BITS)) + 1) * WORDS
    }

    /// The keys of each container in [`WORDS`] words of a bitmap of `words`, for
    /// [`bytes_holding`](Self::bytes_holding).
    pub(crate) fn containers_of(words: &[u64]) -> impl Iterator<Item = (usize, usize)> {
        words.chunks(WORDS).enumerate().map(|(number, words)| {
            let keys: u32 = words.iter().map(|w| w.count_ones()).sum();
            (number, index(u64::from(keys)))
        })
    }

    /// The keys of container `number`, if it has any.
    fn keys(&self, number: usize) -> Option<Keys<'_>> {
        let container = &self.groups[number / GROUP].get()?.0[number % GROUP];
        if let Some(bitmap) = container.bitmap.get() {
            return Some(Keys::Bitmap(bitmap));
        }
        let array = lock(&container.array);
        (!array.is_empty()).then_some(Keys::Array(array))
    }

    /// The number of the last container that has keys.
    fn last(&self) -> Option<usize> {
        (0..CONTAINERS).rev().find(|&c| self.keys(c).is_some())
    }

    /// Number of words [`DenseBits::into_words`] allocates (at most).
    pub(crate) fn word_len(&self) -> usize {
        self.last().map_or(0, |last| (last + 1) * WORDS)
    }

    /// Number of keys set, and the largest.
    pub(crate) fn count_and_max(&self) -> (u64, Option<u32>) {
        let mut n = 0_u64;
        let mut max = None;
        for number in 0..CONTAINERS {
            let (keys, low) = match self.keys(number) {
                None => continue,
                Some(Keys::Array(array)) => {
                    (array.len(), usize::from(*array.last().expect("not empty")))
                }
                Some(Keys::Bitmap(bitmap)) => {
                    let words = bitmap.iter().map(|w| w.load(Ordering::Relaxed));
                    let (mut keys, mut low) = (0, 0);
                    for (j, w) in words.enumerate().filter(|&(_, w)| w != 0) {
                        keys += index(u64::from(w.count_ones()));
                        low = j * 64 + 63 - index(u64::from(w.leading_zeros()));
                    }
                    (keys, low)
                }
            };
            n += widen(keys);
            max = Some(u32::try_from(number << CONTAINER_BITS | low).expect("below 2^32"));
        }
        (n, max)
    }

    /// Calls `f` with every key set, in increasing order, for the containers of
    /// `containers` (a range of container numbers).
    pub(crate) fn for_each_key(
        &self,
        containers: Range<usize>,
        mut f: impl FnMut(u32) -> Result<(), DictionaryError>,
    ) -> Result<(), DictionaryError> {
        for number in containers {
            let mut key =
                |low: usize| f(u32::try_from(number << CONTAINER_BITS | low).expect("below 2^32"));
            match self.keys(number) {
                None => {}
                Some(Keys::Array(array)) => {
                    array.iter().try_for_each(|&low| key(usize::from(low)))?;
                }
                Some(Keys::Bitmap(bitmap)) => {
                    for (j, w) in bitmap.iter().enumerate() {
                        let mut w = w.load(Ordering::Relaxed);
                        while w != 0 {
                            key(j * 64 + index(u64::from(w.trailing_zeros())))?;
                            w &= w - 1;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Number of containers.
    pub(crate) const CONTAINERS: usize = CONTAINERS;

    /// The set as the words of a bitmap, up to the last one with a bit set.
    pub(crate) fn into_words(self) -> Vec<u64> {
        let Some(last) = self.last() else {
            return Vec::new();
        };
        let mut words = Vec::with_capacity((last + 1) * WORDS);
        for number in 0..=last {
            let start = words.len();
            match self.keys(number) {
                Some(Keys::Bitmap(bitmap)) => {
                    words.extend(bitmap.iter().map(|w| w.load(Ordering::Relaxed)));
                }
                array => {
                    words.resize(start + WORDS, 0);
                    if let Some(Keys::Array(array)) = array {
                        for &low in array.iter() {
                            words[start + usize::from(low >> 6)] |= 1 << (low & 63);
                        }
                    }
                }
            }
        }
        while words.last() == Some(&0) {
            words.pop();
        }
        words
    }
}

/// Words per rank block.
const BLOCK_WORDS: usize = 8;

/// A bitmap with a rank directory: the dictionary of dense integer keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RankBitmap {
    words: Vec<u64>,
    /// Number of bits set before each block of `BLOCK_WORDS` words, and the total last.
    blocks: Vec<u32>,
}

impl RankBitmap {
    pub(crate) fn new(words: Vec<u64>) -> Result<Self, DictionaryError> {
        let mut blocks = Vec::with_capacity(words.len().div_ceil(BLOCK_WORDS) + 1);
        let mut total = 0_u64;
        for chunk in words.chunks(BLOCK_WORDS) {
            blocks.push(u32::try_from(total).map_err(|_| super::too_many_nodes(total))?);
            total += chunk.iter().map(|w| u64::from(w.count_ones())).sum::<u64>();
        }
        blocks.push(u32::try_from(total).map_err(|_| super::too_many_nodes(total))?);
        super::check_node_count(total)?;
        Ok(Self { words, blocks })
    }

    pub(crate) fn words(&self) -> &[u64] {
        &self.words
    }

    /// Bytes held in memory.
    pub(crate) fn bytes(words: usize) -> u64 {
        widen(words * 8 + (words.div_ceil(BLOCK_WORDS) + 1) * 4)
    }

    pub(crate) fn len(&self) -> u32 {
        *self.blocks.last().expect("at least one block entry")
    }

    /// The rank of `key` if it is present.
    pub(crate) fn rank(&self, key: u32) -> Option<u32> {
        let bit = index(u64::from(key));
        let w = *self.words.get(bit >> 6)?;
        if w & (1 << (bit & 63)) == 0 {
            return None;
        }
        let word = bit >> 6;
        let block = word / BLOCK_WORDS;
        let mut r = self.blocks[block];
        for &x in &self.words[block * BLOCK_WORDS..word] {
            r += x.count_ones();
        }
        Some(r + (w & ((1 << (bit & 63)) - 1)).count_ones())
    }

    /// The key of rank `r`.
    pub(crate) fn select(&self, r: u32) -> Option<u32> {
        if r >= self.len() {
            return None;
        }
        // The last block whose count before it is <= r.
        let block = self.blocks.partition_point(|&c| c <= r) - 1;
        let mut left = r - self.blocks[block];
        for (i, &w) in self.words[block * BLOCK_WORDS..].iter().enumerate() {
            let ones = w.count_ones();
            if left < ones {
                let mut w = w;
                for _ in 0..left {
                    w &= w - 1;
                }
                let bit = (block * BLOCK_WORDS + i) * 64 + index(u64::from(w.trailing_zeros()));
                return u32::try_from(bit).ok();
            }
            left -= ones;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use everygraph_core::Budget;

    /// Key sets that fill arrays, grow them, turn them into bitmaps, and touch one group
    /// or many: `n` keys, `step` apart from `from`, and every 16th of them once more
    /// far above.
    fn key_sets() -> Vec<Vec<u32>> {
        let spread = |n: u32, from: u32, step: u32| {
            let near = (0..n).map(move |i| from + i.wrapping_mul(step));
            let far =
                (0..n / 16).map(move |i| (1 << 30) + i.wrapping_mul(2_654_435_761) % (1 << 28));
            near.chain(far).collect()
        };
        vec![
            Vec::new(),
            vec![7],
            spread(20_000, 0, 1),
            spread(20_000, 3, 5),
            spread(1_025, 65_536, 1),
            spread(1_024, 1 << 20, 3),
            spread(9_000, 1_000_000, 16),
            spread(3_000, 0, 65_536),
            spread(50_000, 0, 85_899),
        ]
    }

    /// The containers of `keys`, sorted, and how many keys each has.
    fn containers(keys: &[u32]) -> Vec<(usize, usize)> {
        keys.chunk_by(|a, b| a >> CONTAINER_BITS == b >> CONTAINER_BITS)
            .map(|c| (index(u64::from(c[0] >> CONTAINER_BITS)), c.len()))
            .collect()
    }

    /// A set filled from threads holds the keys given, once each, in the bytes its keys
    /// alone give, within their bound, and never reserved more; its words are those of a
    /// plain bitmap, and rank and select are inverse over them.
    #[test]
    fn a_set_filled_from_threads_holds_its_keys_in_the_bytes_they_give() {
        for keys in key_sets() {
            let budget = Budget::new(1 << 30);
            let bits = DenseBits::new(&budget).unwrap();
            let grain = std::num::NonZeroUsize::new(97).unwrap();
            everygraph_core::par::for_each_range(keys.len(), grain, |r| {
                for &k in keys[r].iter().chain(&keys[..1]) {
                    bits.set(k).unwrap();
                }
            });
            let mut sorted = keys.clone();
            sorted.sort_unstable();
            sorted.dedup();
            let (n, max) = (widen(sorted.len()), sorted.last().copied());
            assert_eq!(bits.count_and_max(), (n, max));
            let held = DenseBits::bytes_holding(containers(&sorted));
            assert_eq!(bits.bytes(), held);
            assert_eq!(budget.limit() - budget.available(), held);
            assert_eq!(budget.peak(), held);
            assert!(held <= DenseBits::bytes_at_most(n, max.unwrap_or(0)));
            let mut seen = Vec::new();
            bits.for_each_key(0..DenseBits::CONTAINERS, |k| {
                seen.push(k);
                Ok(())
            })
            .unwrap();
            assert_eq!(seen, sorted);
            assert_eq!(bits.word_len(), max.map_or(0, DenseBits::words_through));
            let words = bits.into_words();
            assert_eq!(
                DenseBits::bytes_holding(DenseBits::containers_of(&words)),
                held
            );
            let rb = RankBitmap::new(words).unwrap();
            assert_eq!(rb.len(), u32::try_from(sorted.len()).unwrap());
            for (r, &k) in sorted.iter().enumerate() {
                let r = u32::try_from(r).unwrap();
                assert_eq!(rb.rank(k), Some(r));
                assert_eq!(rb.select(r), Some(k));
            }
            assert_eq!(rb.select(rb.len()), None);
            assert_eq!(rb.rank(u32::MAX), None);
        }
    }

    /// An array has room for its keys, at most 8 or a quarter above them, never more
    /// than the largest array, and a container takes no less with one key more, a
    /// bitmap above the largest array. A container of any count takes at most what
    /// [`DenseBits::bytes_at_most`] gives one alone, which grows by less with each key
    /// (it is concave).
    #[test]
    fn a_container_is_within_its_bound_at_every_count() {
        let alone = |keys: usize| {
            DenseBits::bytes_at_most(widen(keys), 0).saturating_sub(EMPTY + GROUP_BYTES)
        };
        for keys in 1..=ARRAY_KEYS + 2 {
            let bytes = container_bytes(keys);
            assert!(
                bytes >= container_bytes(keys - 1) && bytes <= alone(keys),
                "{keys}"
            );
            assert!(alone(keys + 1) - alone(keys) <= alone(keys) - alone(keys - 1) + 1);
            if keys <= ARRAY_KEYS {
                let room = array_room(keys);
                assert!(room >= keys && room <= ARRAY_KEYS);
                assert!(room == 8 || 4 * room < 5 * keys, "{keys}: {room}");
                assert_eq!(bytes, widen(2 * room) + BLOCK);
            }
        }
        assert_eq!(container_bytes(ARRAY_KEYS), ARRAY_BYTES);
        assert_eq!(container_bytes(ARRAY_KEYS + 1), BITMAP_BYTES);
        assert_eq!(container_bytes(1 << CONTAINER_BITS), BITMAP_BYTES);
        assert_eq!(alone(1 << CONTAINER_BITS), BITMAP_BYTES);
    }

    /// A set that the budget does not hold is refused, for its own purpose, at the key
    /// that needs a block; it keeps the keys it has, and takes those that need none.
    #[test]
    fn a_set_that_does_not_fit_the_budget_is_refused() {
        assert!(DenseBits::new(&Budget::new(EMPTY - 1)).is_err());
        let budget = Budget::new(EMPTY + GROUP_BYTES + container_bytes(8));
        let bits = DenseBits::new(&budget).unwrap();
        for key in 0..8 {
            bits.set(key).unwrap();
        }
        for key in [8, 1 << CONTAINER_BITS, u32::MAX] {
            match bits.set(key) {
                Err(DictionaryError::Budget(b)) => assert_eq!(b.purpose, PURPOSE),
                other => panic!("{other:?}"),
            }
        }
        bits.set(3).unwrap();
        assert_eq!(bits.count_and_max(), (8, Some(7)));
        let empty = RankBitmap::new(Vec::new()).unwrap();
        assert_eq!(empty.len(), 0);
        assert_eq!(empty.rank(0), None);
    }
}
