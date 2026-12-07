// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Dense integer keys: the set of keys in `0..2^32` seen while the input is read, and the
//! rank directory that turns it into a dictionary (the dense id of a key is the number of
//! keys below it).
//!
//! The set holds each range of 2^16 keys in a container of its own, as a Roaring bitmap
//! does (Chambi, Lemire et al. 2016; the bitmap of Lucene, Spark and Druid): a table of
//! the keys' low 16 bits while it has at most 96 of them, a bitmap of 8 KiB above. Any
//! number of threads fill it and none waits for another: a slot of a table is written
//! once, by a compare and swap, and a bit of a bitmap by an atomic or; a key the set
//! holds is found by loads alone, so threads that read the same keys share no write.
//! Only a block that is made (a group, a table, a bitmap) takes a lock, the
//! reservation's. No block is replaced or given back while keys are set: a table is not
//! an array that grows, as Roaring's is, because safe code cannot free a block that
//! other threads read without a lock they all take. So a table is small (260 bytes),
//! and a container that becomes a bitmap keeps it until every key is set: then the set
//! is settled ([`DenseBits::settle`]), which gives those tables back, and read
//! ([`Settled`]). What the set holds follows from its keys alone
//! ([`DenseBits::bytes_holding`], [`DenseBits::bytes_at_most`]).

use std::ops::Range;
use std::sync::atomic::{AtomicU16, AtomicU64, Ordering};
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
/// touched: keys in a narrow range take a narrow table of groups.
const GROUP: usize = 64;
/// Slots of a container's table.
const SLOTS: usize = 128;
/// The most keys a container holds in its table alone: three quarters of its slots, so
/// that a key is found in two or three of them.
const TABLE_KEYS: usize = SLOTS / 4 * 3;
const TABLE_BYTES: u64 = size_of::<Table>() as u64;
const BITMAP_BYTES: u64 = size_of::<Bitmap>() as u64;
const GROUP_BYTES: u64 = size_of::<Group>() as u64;
/// What the set holds before any key: the table of its groups.
const EMPTY: u64 = (CONTAINERS / GROUP * size_of::<OnceLock<Box<Group>>>()) as u64;

pub(super) const PURPOSE: &str = "id dictionary dense bitmap";

type Bitmap = [AtomicU64; WORDS];

/// The first keys of one range of 2^16, by their low 16 bits: an open-addressed table
/// whose slots are written once. An empty slot is 0, so the key 0 has a slot of its
/// own, `zero`.
struct Table {
    /// The slots written.
    keys: AtomicU16,
    zero: AtomicU16,
    slots: [AtomicU16; SLOTS],
}

/// What [`Table::put`] did with a key.
enum Put {
    /// The table held it.
    Held,
    /// It is written.
    Added,
    /// The table holds [`TABLE_KEYS`] other keys, or more: it is not written.
    Full,
}

impl Table {
    fn new() -> Box<Self> {
        Box::new(Self {
            keys: AtomicU16::new(0),
            zero: AtomicU16::new(0),
            slots: std::array::from_fn(|_| AtomicU16::new(0)),
        })
    }

    /// The slot the search of `low` begins at (multiplicative hashing: keys a fixed step
    /// apart begin far apart).
    fn home(low: u16) -> usize {
        (usize::from(low.wrapping_mul(0x9E37)) * SLOTS) >> 16
    }

    /// Whether the table holds `low`, else the first free slot of those `low` is looked
    /// for in, if one is. The slots and their order are the same for every thread, so
    /// the first of them that is free is the one slot `low` is ever written in.
    fn find(&self, low: u16) -> Result<(), Option<&AtomicU16>> {
        if low == 0 {
            return match self.zero.load(Ordering::Relaxed) {
                0 => Err(Some(&self.zero)),
                _ => Ok(()),
            };
        }
        let home = Self::home(low);
        for at in home..home + SLOTS {
            let slot = &self.slots[at % SLOTS];
            match slot.load(Ordering::Relaxed) {
                0 => return Err(Some(slot)),
                held if held == low => return Ok(()),
                _ => {}
            }
        }
        Err(None)
    }

    /// Holds `low` from now on, unless the table is full. A key the table holds is
    /// found by loads alone.
    fn put(&self, low: u16) -> Put {
        // What the slot of `low` holds: the key, and 1 in the slot of the key 0.
        let mark = low.max(1);
        let mut full = false;
        loop {
            let Err(free) = self.find(low) else {
                return Put::Held;
            };
            // Every key counted is in its slot, and the count is read after the slots it
            // counts (it is released with each key and acquired here): once the count
            // is full, a search that does not find `low` shows a key the table has no
            // room for, whatever the other threads do. Before, one of them may be
            // writing `low` itself.
            let Some(free) = free.filter(|_| !full) else {
                return Put::Full;
            };
            if self.len() >= TABLE_KEYS {
                full = true;
                continue;
            }
            let swap = free.compare_exchange(0, mark, Ordering::Relaxed, Ordering::Relaxed);
            if swap.is_ok() {
                self.keys.fetch_add(1, Ordering::AcqRel);
                return Put::Added;
            }
            // Another key took the slot, or another thread wrote this one: look again.
        }
    }

    /// The slots written.
    fn len(&self) -> usize {
        usize::from(self.keys.load(Ordering::Acquire))
    }

    /// The keys of the table in increasing order, and how many they are. Slots written
    /// while this reads may be left out.
    fn sorted(&self) -> ([u16; SLOTS + 1], usize) {
        let mut keys = [0; SLOTS + 1];
        let mut n = usize::from(self.zero.load(Ordering::Relaxed) != 0);
        for slot in &self.slots {
            let low = slot.load(Ordering::Relaxed);
            if low != 0 {
                keys[n] = low;
                n += 1;
            }
        }
        keys[..n].sort_unstable();
        (keys, n)
    }
}

/// The keys of one range of 2^16: in `table` until there are more than
/// [`TABLE_KEYS`], then in `bitmap` too. While keys are set, a container with keys has
/// its table; once the set is settled, its table or its bitmap.
#[derive(Default)]
struct Container {
    bitmap: OnceLock<Box<Bitmap>>,
    table: OnceLock<Box<Table>>,
}

struct Group([Container; GROUP]);

impl Group {
    fn new() -> Box<Self> {
        Box::new(Self(std::array::from_fn(|_| Container::default())))
    }
}

/// The keys a container holds, as it holds them.
#[expect(
    clippy::large_enum_variant,
    reason = "the keys of a table are read on the stack: the heap holds what is reserved"
)]
enum Keys<'s> {
    /// In increasing order.
    Table([u16; SLOTS + 1], usize),
    Bitmap(&'s Bitmap),
}

/// Bytes the set of some keys holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SetBytes {
    /// While the keys are set: a container that has its bitmap keeps its table.
    pub(crate) filled: u64,
    /// Once they are, each such table given back ([`DenseBits::settle`]).
    pub(crate) settled: u64,
}

impl SetBytes {
    /// A set of `bytes` bytes at the most, settled or not.
    pub(crate) fn at_most(bytes: u64) -> Self {
        Self {
            filled: bytes,
            settled: bytes,
        }
    }
}

/// The set of keys seen, shared by every reader thread.
pub(crate) struct DenseBits<'a> {
    groups: Vec<OnceLock<Box<Group>>>,
    /// What the set holds. A block is made under this lock: one at a time.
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

/// Sets bit `low` of `bitmap`: a bit that is set is not written again.
fn set_bit(bitmap: &Bitmap, low: usize) {
    let (word, bit) = (&bitmap[low >> 6], 1 << (low & 63));
    if word.load(Ordering::Relaxed) & bit == 0 {
        word.fetch_or(bit, Ordering::Relaxed);
    }
}

/// Bytes a container of `keys` keys holds while keys are set, and once the set is
/// settled.
fn container_bytes(keys: usize) -> (u64, u64) {
    match keys {
        0 => (0, 0),
        1..=TABLE_KEYS => (TABLE_BYTES, TABLE_BYTES),
        _ => (TABLE_BYTES + BITMAP_BYTES, BITMAP_BYTES),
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

    /// The block of `cell`, made by `new` if there is none: reserved, then allocated,
    /// under the reservation's lock.
    #[cold]
    fn made<'s, T>(
        &self,
        cell: &'s OnceLock<Box<T>>,
        new: fn() -> Box<T>,
    ) -> Result<&'s T, DictionaryError> {
        let mut held = lock(&self.held);
        if cell.get().is_none() {
            held.grow(widen(size_of::<T>()))?;
        }
        Ok(cell.get_or_init(new))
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
            None => self.made(group, Group::new)?,
        };
        let container = &group.0[number % GROUP];
        if let Some(bitmap) = container.bitmap.get() {
            set_bit(bitmap, low);
            return Ok(());
        }
        let table = match container.table.get() {
            Some(table) => table,
            None => self.made(&container.table, Table::new)?,
        };
        match table.put(u16::try_from(low).expect("below 2^16")) {
            // A table that threads at once filled past its most keeps a key only
            // beside the bitmap: also a key set again after its bitmap was refused.
            Put::Held | Put::Added if table.len() <= TABLE_KEYS => return Ok(()),
            Put::Held | Put::Added | Put::Full => {}
        }
        // More keys than the table holds alone. The bitmap is made empty: it gets a key
        // of the table when the key is next set, or when the set is settled.
        let bitmap = self.made(&container.bitmap, || {
            let bitmap: Box<[AtomicU64]> = (0..WORDS).map(|_| AtomicU64::new(0)).collect();
            bitmap.try_into().expect("of `WORDS` words")
        })?;
        set_bit(bitmap, low);
        Ok(())
    }

    /// Bytes the set holds.
    #[cfg(test)]
    fn bytes(&self) -> u64 {
        lock(&self.held).bytes()
    }

    /// Ends the setting of keys: gives back the table of every container that has its
    /// bitmap, its keys set there, and returns the set to read.
    pub(crate) fn settle(mut self) -> Settled<'a> {
        let held = self.held.get_mut().unwrap_or_else(PoisonError::into_inner);
        let filled = held.bytes();
        let mut given = 0;
        for group in self.groups.iter_mut().filter_map(OnceLock::get_mut) {
            for container in &mut group.0 {
                let Some(bitmap) = container.bitmap.get() else {
                    continue;
                };
                if let Some(table) = container.table.take() {
                    let (keys, n) = table.sorted();
                    for &low in &keys[..n] {
                        set_bit(bitmap, usize::from(low));
                    }
                    given += TABLE_BYTES;
                }
            }
        }
        held.shrink_to(filled - given);
        Settled { bits: self, filled }
    }

    /// Bytes the set of some keys holds, whatever the order they were set in and the
    /// threads that set them, from the number of each container that holds keys, in
    /// increasing order, and its keys.
    pub(crate) fn bytes_holding(containers: impl IntoIterator<Item = (usize, usize)>) -> SetBytes {
        let mut group = None;
        let mut held = SetBytes {
            filled: EMPTY,
            settled: EMPTY,
        };
        for (number, keys) in containers {
            let (mut filled, mut settled) = container_bytes(keys);
            if keys > 0 && group.replace(number / GROUP) != Some(number / GROUP) {
                filled += GROUP_BYTES;
                settled += GROUP_BYTES;
            }
            held.filled += filled;
            held.settled += settled;
        }
        held
    }

    /// The most the set of `keys` keys holds while they are set, the largest `largest`:
    /// every group and container it can touch, a container its table with its first key
    /// and, for each key more, what each of the keys that make it a bitmap adds, up to
    /// a bitmap. That bounds what a container holds ([`container_bytes`]) and is
    /// concave, so keys spread evenly take the most.
    pub(crate) fn bytes_at_most(keys: u64, largest: u32) -> u64 {
        let touched = |bits: u32| keys.min(u64::from(largest >> bits) + 1);
        let groups = touched(CONTAINER_BITS + GROUP.trailing_zeros());
        let containers = touched(CONTAINER_BITS);
        let more = (keys - containers)
            .saturating_mul(BITMAP_BYTES)
            .div_ceil(widen(TABLE_KEYS));
        EMPTY
            + groups * GROUP_BYTES
            + containers * TABLE_BYTES
            + more.min(containers * BITMAP_BYTES)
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

    /// Number of containers.
    pub(crate) const CONTAINERS: usize = CONTAINERS;
}

/// The set once every key is set ([`DenseBits::settle`]): a container holds its keys in
/// its table or in its bitmap, not in both.
pub(crate) struct Settled<'a> {
    bits: DenseBits<'a>,
    /// Bytes the set held while its keys were set.
    filled: u64,
}

impl std::fmt::Debug for Settled<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Settled").finish_non_exhaustive()
    }
}

impl Settled<'_> {
    /// Bytes the set held while its keys were set, and holds now.
    pub(crate) fn held(&self) -> SetBytes {
        SetBytes {
            filled: self.filled,
            settled: lock(&self.bits.held).bytes(),
        }
    }

    /// The keys of container `number`, if it has any.
    fn keys(&self, number: usize) -> Option<Keys<'_>> {
        let container = &self.bits.groups[number / GROUP].get()?.0[number % GROUP];
        if let Some(bitmap) = container.bitmap.get() {
            return Some(Keys::Bitmap(bitmap));
        }
        let (keys, n) = container.table.get()?.sorted();
        (n > 0).then_some(Keys::Table(keys, n))
    }

    /// The number of the last container that has keys.
    fn last(&self) -> Option<usize> {
        (0..CONTAINERS).rev().find(|&c| self.keys(c).is_some())
    }

    /// Number of words [`Settled::into_words`] allocates (at most).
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
                Some(Keys::Table(keys, n)) => (n, usize::from(keys[n - 1])),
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
                Some(Keys::Table(keys, n)) => {
                    keys[..n]
                        .iter()
                        .try_for_each(|&low| key(usize::from(low)))?;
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
                table => {
                    words.resize(start + WORDS, 0);
                    if let Some(Keys::Table(keys, n)) = table {
                        for &low in &keys[..n] {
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

    /// Key sets that fill tables, to their last key and one past it, make bitmaps, and
    /// touch one group or many: `n` keys, `step` apart from `from`, and every 16th of
    /// them once more far above.
    fn key_sets() -> Vec<Vec<u32>> {
        let spread = |n: usize, from: u32, step: u32| {
            let n = u32::try_from(n).unwrap();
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
            spread(TABLE_KEYS + 1, 65_536, 1),
            spread(TABLE_KEYS, 1 << 20, 3),
            spread(TABLE_KEYS + 1, 0, 683),
            spread(TABLE_KEYS, 3 << 16, 683),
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
    /// alone give, within their bound, and never reserved more; settled, it holds a
    /// bitmap without its table. Its words are those of a plain bitmap, and rank and
    /// select are inverse over them. Every thread sets every key: a table at its last
    /// key is raced for, 200 times for each of the small sets.
    #[test]
    fn a_set_filled_from_threads_holds_its_keys_in_the_bytes_they_give() {
        let threads = std::num::NonZeroUsize::new(8).unwrap();
        let rounds = |keys: &[u32]| if keys.len() < 1_000 { 200 } else { 1 };
        let cases = key_sets();
        let cases = cases
            .iter()
            .flat_map(|keys| (0..rounds(keys)).map(move |r| (keys, r)));
        everygraph_core::par::with_threads(threads, || cases.for_each(filled)).unwrap();
    }

    /// Fills a set with `keys` from 8 threads at once, each from another place of the
    /// order in an even `round` and all from one place in an odd one, and checks what it
    /// holds; in round 0, its keys and words too.
    fn filled((keys, round): (&Vec<u32>, usize)) {
        let threads = 8;
        let budget = Budget::new(1 << 30);
        let bits = DenseBits::new(&budget).unwrap();
        let together = std::sync::Barrier::new(threads);
        everygraph_core::par::for_each_range(threads, std::num::NonZeroUsize::MIN, |r| {
            together.wait();
            let apart = (round + 1) % 2 * r.start * keys.len() / threads;
            let from = (apart + round) % keys.len().max(1);
            for &k in keys[from..].iter().chain(&keys[..from]) {
                bits.set(k).unwrap();
            }
        });
        let mut sorted = keys.clone();
        sorted.sort_unstable();
        sorted.dedup();
        let (n, max) = (widen(sorted.len()), sorted.last().copied());
        let held = DenseBits::bytes_holding(containers(&sorted));
        assert_eq!(bits.bytes(), held.filled);
        assert_eq!(budget.used(), held.filled);
        assert!(held.filled <= DenseBits::bytes_at_most(n, max.unwrap_or(0)));
        let bits = bits.settle();
        assert_eq!(bits.held(), held);
        assert_eq!(budget.used(), held.settled);
        assert_eq!(budget.peak(), held.filled);
        assert_eq!(bits.count_and_max(), (n, max));
        // The words once for each set: they span the keys far above.
        if round > 0 {
            return;
        }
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

    /// A bitmap is made empty beside a full table: the keys of the table that are not
    /// set again are in the bitmap once the set is settled, counted once each.
    #[test]
    fn a_bitmap_has_the_keys_of_its_table_once_the_set_is_settled() {
        let keys: Vec<u32> = (0..=u32::try_from(TABLE_KEYS).unwrap())
            .map(|i| i * 600)
            .collect();
        let budget = Budget::new(1 << 20);
        let bits = DenseBits::new(&budget).unwrap();
        keys.iter().for_each(|&k| bits.set(k).unwrap());
        let held = DenseBits::bytes_holding([(0, keys.len())]);
        assert_eq!(bits.bytes(), held.filled);
        let bits = bits.settle();
        assert_eq!(bits.held(), held);
        let mut seen = Vec::new();
        bits.for_each_key(0..1, |k| {
            seen.push(k);
            Ok(())
        })
        .unwrap();
        assert_eq!(seen, keys);
        assert_eq!(
            bits.count_and_max(),
            (widen(keys.len()), keys.last().copied())
        );
        let ones: u32 = bits.into_words().iter().map(|w| w.count_ones()).sum();
        assert_eq!(index(u64::from(ones)), keys.len());
    }

    /// Threads that fill a table at once may put a key past its most, and the bitmap
    /// of the one that did may be refused: the key is then in the table, with no
    /// bitmap. Set again, it makes the bitmap, so that the set holds what its keys give.
    /// The key past the most is written here as such a thread writes it.
    #[test]
    fn a_key_set_again_in_a_table_past_its_most_makes_the_bitmap() {
        let budget = Budget::new(1 << 20);
        let bits = DenseBits::new(&budget).unwrap();
        let most = u16::try_from(TABLE_KEYS).unwrap();
        (0..most).for_each(|key| bits.set(u32::from(key)).unwrap());
        let table = bits.groups[0].get().unwrap().0[0].table.get().unwrap();
        let Err(Some(free)) = table.find(most) else {
            panic!("no free slot");
        };
        free.store(most, Ordering::Relaxed);
        table.keys.fetch_add(1, Ordering::AcqRel);
        let held = |keys| DenseBits::bytes_holding([(0, keys)]).filled;
        assert_eq!(bits.bytes(), held(TABLE_KEYS));
        bits.set(u32::from(most)).unwrap();
        assert_eq!(bits.bytes(), held(TABLE_KEYS + 1));
        let all = (widen(TABLE_KEYS + 1), Some(u32::from(most)));
        assert_eq!(bits.settle().count_and_max(), all);
    }

    /// Every range full, as identifiers from 0 fill them: the settled set, which the
    /// rank bitmap is a copy of, holds for a range its bitmap and its place in a
    /// group, 32 B, and no table. A set that held one slot of 24 B for each of the
    /// 65,536 ranges, touched or not, would hold more up to 48,640 ranges; the settled
    /// set holds 32 B more for each range above them.
    #[test]
    fn a_settled_set_of_full_ranges_holds_no_table() {
        let flat = |ranges: u64| widen(CONTAINERS) * 24 + ranges * BITMAP_BYTES;
        for ranges in [64, 5_376, 48_640, 48_704, 65_536_usize] {
            let held = DenseBits::bytes_holding((0..ranges).map(|c| (c, 1 << CONTAINER_BITS)));
            let ranges = widen(ranges);
            assert_eq!(held.filled - held.settled, ranges * TABLE_BYTES);
            let above = ranges.saturating_sub(48_640) * 32;
            assert!(held.settled <= flat(ranges) + above, "{ranges}");
            assert!(
                above == 0 || held.settled == flat(ranges) + above,
                "{ranges}"
            );
        }
    }

    /// A table holds every key of a range up to its most, the key 0 and the key 1 apart,
    /// each found once it is put, and no key more; whatever the keys, even ones that
    /// all begin at one slot.
    #[test]
    fn a_table_holds_its_keys_once_each_and_no_more_than_its_most() {
        let one_slot: Vec<u16> = (1..=u16::MAX)
            .filter(|&low| Table::home(low) == 5)
            .collect();
        assert!(one_slot.len() > TABLE_KEYS);
        let from_zero: Vec<u16> = (0..=u16::MAX).collect();
        let from_top: Vec<u16> = (0..=u16::MAX).rev().collect();
        for keys in [&one_slot, &from_zero, &from_top] {
            let table = Table::new();
            for (i, &low) in keys.iter().enumerate() {
                match table.put(low) {
                    Put::Added => assert!(table.len() == i + 1 && i < TABLE_KEYS),
                    Put::Full => assert!(i >= TABLE_KEYS),
                    Put::Held => panic!("{low} was not put"),
                }
                assert!(i >= TABLE_KEYS || matches!(table.put(low), Put::Held));
            }
            let (held, n) = table.sorted();
            let mut first = keys[..TABLE_KEYS].to_vec();
            first.sort_unstable();
            assert_eq!(held[..n], first);
        }
    }

    /// A container takes no less with one key more, a bitmap beside its table above
    /// the most its table holds. A container of any count takes at most what
    /// [`DenseBits::bytes_at_most`] gives one alone, which grows by less with each key
    /// (it is concave).
    #[test]
    fn a_container_is_within_its_bound_at_every_count() {
        let alone = |keys: usize| {
            DenseBits::bytes_at_most(widen(keys), 0).saturating_sub(EMPTY + GROUP_BYTES)
        };
        let container_bytes = |keys| container_bytes(keys).0;
        for keys in 1..=TABLE_KEYS + 2 {
            let bytes = container_bytes(keys);
            assert!(
                bytes >= container_bytes(keys - 1) && bytes <= alone(keys),
                "{keys}"
            );
            assert!(alone(keys + 1) - alone(keys) <= alone(keys) - alone(keys - 1) + 1);
        }
        assert_eq!(container_bytes(TABLE_KEYS), TABLE_BYTES);
        assert_eq!(container_bytes(TABLE_KEYS + 1), TABLE_BYTES + BITMAP_BYTES);
        assert_eq!(alone(TABLE_KEYS + 1), TABLE_BYTES + BITMAP_BYTES);
        assert_eq!(alone(1 << CONTAINER_BITS), TABLE_BYTES + BITMAP_BYTES);
        // Two groups of 64 containers, each key in a range of its own.
        assert_eq!(
            DenseBits::bytes_at_most(100, u32::MAX),
            EMPTY + 100 * (GROUP_BYTES + TABLE_BYTES)
        );
        assert_eq!(
            DenseBits::bytes_at_most(100, (65 << CONTAINER_BITS) - 1),
            EMPTY + 2 * GROUP_BYTES + 65 * TABLE_BYTES + (35 * BITMAP_BYTES).div_ceil(96)
        );
    }

    /// A set that the budget does not hold is refused, for its own purpose, at the key
    /// that needs a block; it keeps the keys it has, and takes those that need none.
    #[test]
    fn a_set_that_does_not_fit_the_budget_is_refused() {
        assert!(DenseBits::new(&Budget::new(EMPTY - 1)).is_err());
        let budget = Budget::new(EMPTY + GROUP_BYTES + 2 * TABLE_BYTES - 1);
        let bits = DenseBits::new(&budget).unwrap();
        let most = u32::try_from(TABLE_KEYS).unwrap();
        for key in 0..most {
            bits.set(key).unwrap();
        }
        for key in [most, 1 << CONTAINER_BITS, u32::MAX] {
            match bits.set(key) {
                Err(DictionaryError::Budget(b)) => assert_eq!(b.purpose, PURPOSE),
                other => panic!("{other:?}"),
            }
        }
        bits.set(3).unwrap();
        assert_eq!(bits.bytes(), EMPTY + GROUP_BYTES + TABLE_BYTES);
        let bits = bits.settle();
        assert_eq!(bits.count_and_max(), (u64::from(most), Some(most - 1)));
        let empty = RankBitmap::new(Vec::new()).unwrap();
        assert_eq!(empty.len(), 0);
        assert_eq!(empty.rank(0), None);
    }
}
