// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Building a dictionary: the distinct-key pass with spilling, then three phases over
//! what it spilled. The phases are described in the module documentation ("How a
//! dictionary is built").
//!
//! The builder is byte-identical for the same input and options at any thread count
//! and budget; that is a property of this implementation (each step whose grouping
//! depends on threads or budget is followed by an ordering by key, hash or position),
//! not of the format, which a reader needs only to read.

use std::io::Write;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

use everygraph_core::le::{u32_at, u64_at};
use everygraph_core::{
    ByteSource, InsufficientBudget, MemoryAccountant, Pages, par, usize_of, widen,
};

use super::dense::{DenseBits, Near, PURPOSE as BITMAP, RankBitmap, SetBytes, Settled};
use super::dict::{Dictionary, Header, Repr, SectionWriters};
use super::hash::{FINE, FINE_BITS, KeyHash, index, top_bits};
use super::kind::{
    Detector, IdColumnType, Key, KeyKind, MAX_FIXED_WIDTH, MAX_KEY_BYTES, dense_base, dense_index,
};
pub(super) use super::lengths::SKETCH_BYTES;
use super::lengths::{KeyLengths, KeySketch};
use super::mphf::{Mphf, Part, PartError, build_part, part_bits_for};
use super::scratch::{
    Buf, Reservation, Scatter, Scratch, Spill, WRITE_BUFFER, buf, filled, in_rounds, read_all,
};
use super::table::{Credit, Inserted, KeyTable};
use super::{DictionaryError, IdOrder, Layout, check_node_count};

/// One key in 2^`SAMPLE_BITS` (by hash) is kept in the sample that sizes the phases.
const SAMPLE_BITS: u32 = 10;
/// The smallest table a worker can hold a key of [`MAX_KEY_BYTES`] in: 1,024 entries
/// (40 KiB), 2,048 slots (8 KiB) and a 64 KiB arena.
const TABLE_BASE: u64 = 112 << 10;
/// What a worker needs to spill its table: the write buffers of its runs and of their
/// sample, a run's index and one record.
const FLUSH_BYTES: u64 = (2 * WRITE_BUFFER + (FINE + 1) * 8 + MAX_KEY_BYTES + 64) as u64;
/// Runs are read through a window of this size (at least one record), so that the
/// memory a reader holds does not depend on how the keys were spread over runs.
const READ_WINDOW: usize = 256 << 10;
/// Memory each worker holds for the whole pass, reserved as the worker is made: with it
/// a worker can always spill and go on, however the rest of the budget is shared out.
pub(super) const WORKER_BASE: u64 = TABLE_BASE + FLUSH_BYTES;
/// What a worker of the hashed form holds: its base and its sketch of the distinct keys.
const SKETCHED_BASE: u64 = WORKER_BASE + SKETCH_BYTES;
/// What a phase-C bucket holds beside its write buffer, at most: its spill writer, its
/// source, its splitter and its counts in the vectors of the passes.
const BUCKET_SMALL: usize = 512;
/// Most workers a collector makes.
const MAX_WORKERS: u64 = 1024;
/// What a worker of a bitmap keeps at the most: its state, twice while the pool's vector
/// grows, and the invalid keys it shows, 16 of 64 bytes of any text. It keeps no table.
pub(super) const BITMAP_WORKER: u64 = 6 << 10;
/// The workers of a bitmap whose keep the first one's base holds.
pub(super) const BITMAP_WORKERS: u64 = WORKER_BASE / BITMAP_WORKER;
/// What the distinct-key pass and its units reserve.
const DISTINCT_KEYS: &str = "id dictionary distinct keys";

/// How many workers a collector makes when `available` bytes of the budget are left:
/// one per 32 bases, 1 to 1,024. A function of the budget alone, not of the threads.
pub(crate) fn worker_cap(available: u64) -> u64 {
    (available / (32 * SKETCHED_BASE)).clamp(1, MAX_WORKERS)
}
/// What [`build_dictionary`] needs at the least, beside the blocks it reads
/// ([`bitmap_least`], [`hashed_least`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Working {
    /// While the blocks are read: one worker's base, or the bitmap.
    pub(crate) collecting: u64,
    /// Once they are given back: the least room from which the passes that make the
    /// dictionary of the keys collected all fit, in it and in every larger one.
    pub(crate) building: u64,
}

impl Working {
    /// These needs of a hashed form whose keys come from the set `held`, which took
    /// `collecting` while the blocks were read and is held, settled, while the form is
    /// built.
    pub(crate) fn after(self, collecting: u64, held: SetBytes) -> Self {
        Self {
            collecting,
            building: held.settled + self.building,
        }
    }
}

/// A count of keys that follows their hashes (the sample, a part, a unit), whose mean is
/// `mean`: four standard deviations above it, and below it, the square root rounded up.
pub(super) fn above(mean: u64) -> u64 {
    mean + 4 * ceil_sqrt(mean) + 4
}

pub(super) fn below(mean: u64) -> u64 {
    mean.saturating_sub(4 * ceil_sqrt(mean) + 4)
}

/// The most the mean of a count that follows hashes is when `seen` were counted: the mean
/// `m` that `seen` is four standard deviations below, `m − 4 √m = seen`. A count of none
/// bounds its mean at 16, where [`above`] of a mean of 0 allows a count of 4.
pub(super) fn mean_at_most(seen: u64) -> u64 {
    seen + 4 * ceil_sqrt(seen + 4) + 8
}

pub(super) fn ceil_sqrt(x: u64) -> u64 {
    let r = x.isqrt();
    if r * r < x { r + 1 } else { r }
}

/// What is known of the sample that sizes the passes of a hashed form
/// ([`Distinct::build`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sampled {
    /// Nothing: its keys follow their hashes, four standard deviations around their
    /// share.
    Unknown,
    /// The parts it gave the hash function, `2^bits`.
    Parts(u32),
    /// Its keys and their bytes.
    Keys { keys: u64, bytes: u64 },
}

impl Sampled {
    /// The part bits the sample gave, when they are known.
    fn bits(self) -> Option<u32> {
        match self {
            Self::Unknown => None,
            Self::Parts(bits) => Some(bits),
            Self::Keys { keys, .. } => Some(part_bits_for(keys << SAMPLE_BITS)),
        }
    }
}

/// The parts the sample of `keys` keys gives a hash function, as part bits: at the least
/// and at the most, its count four standard deviations above and below its mean.
fn part_bits_range(keys: u64) -> (u32, u32) {
    let parts = |sampled: u64| part_bits_for(sampled << SAMPLE_BITS);
    (
        parts(below(keys >> SAMPLE_BITS)),
        parts(above(keys >> SAMPLE_BITS)),
    )
}

/// The most the hash function of `keys` keys holds in `2^bits` parts, or in as many as
/// its sample may give: the start of each part's slots and the parts.
pub(crate) fn hashed_resident(keys: u64, bits: Option<u32>) -> u64 {
    let parts = 1_u64 << bits.unwrap_or(part_bits_range(keys).1);
    // Each part rounds its buckets and its slots up, and has its own header.
    Part::bytes_for(u32::try_from(keys).unwrap_or(u32::MAX)) + parts * (Part::bytes_for(1) + 4)
}

/// What [`build_dictionary`] needs at the least for integer keys from 0 kept in a bitmap,
/// the largest `largest`, collected in the set `held`: the rank bitmap is a copy of the
/// set once it is settled.
pub(crate) fn bitmap_least(held: SetBytes, largest: u32) -> Working {
    Working {
        collecting: held.filled + WORKER_BASE,
        building: held.settled + RankBitmap::bytes(DenseBits::words_through(largest)),
    }
}

/// What [`build_dictionary`] needs at the least for the hashed form of keys of `lengths`
/// in `layout`, its passes sized as `sample` says, by the sizes they take; counts that
/// follow the keys' hashes are taken four standard deviations above their mean, or, with
/// `anywhere`, as high as any keys can make them.
pub(crate) fn hashed_least(
    lengths: &KeyLengths,
    sample: Sampled,
    layout: Layout,
    anywhere: bool,
) -> Working {
    Working {
        collecting: SKETCHED_BASE,
        building: Passes::new(lengths, sample, layout, anywhere).least(),
    }
}

/// The least and the most bytes of a task of the phases.
const TASK_LEAST: u64 = 1 << 20;
const TASK_MOST: u64 = 1 << 30;

/// The bytes of a task of the phases when `available` bytes of the budget are free: an
/// eighth of them.
fn task_bytes(available: u64) -> u64 {
    (available / 8).clamp(TASK_LEAST, TASK_MOST)
}

/// Bytes of a key of a sample of `sampled` keys of `bytes` bytes, on average.
fn sampled_key(sampled: u64, bytes: u64) -> u64 {
    bytes.checked_div(sampled).unwrap_or(16)
}

/// Phase C's buckets for a sample of `sampled` keys of `key` bytes on average, in tasks
/// of `task` bytes: three times the bytes of the records estimated, at most one more
/// than the sample cuts.
fn order_buckets(sampled: u64, key: u64, task: u64) -> u64 {
    let record = 8 + 4 + 4 + 4 + key;
    (sampled << SAMPLE_BITS)
        .saturating_mul(record * 3)
        .div_ceil(task)
        .clamp(1, sampled + 1)
}

/// The most records of a range of phase D for keys of `key` bytes on average, in tasks
/// of `task` bytes ([`Scatter::new`]).
fn range_records(key: u64, task: u64) -> u64 {
    (task / 3 / (8 + key)).max(1 << 12)
}

/// The passes of the hashed form of keys of some lengths, once the keys are collected:
/// the sizes [`Collector::finish`] and [`Distinct::build`] take, pass by pass. The
/// sample, a unit and a part take keys by their hashes, a share of the bytes
/// ([`KeyLengths::share`]). A phase-C bucket takes the keys between two keys of the
/// sample in their order, which may put the longest together, and a range of phase D
/// takes a count of keys that their number alone gives: at most the bytes of that many
/// of the longest keys. With `anywhere`, no count rests on the hashes: every key may
/// fall in one unit, one part and one bucket, and in the sample when it is not known.
struct Passes<'a> {
    lengths: &'a KeyLengths,
    sample: Sampled,
    layout: Layout,
    anywhere: bool,
    /// The keys of the sample and their bytes: known, or at the most.
    sampled: (u64, u64),
    /// Bytes of a key of the sample on average, by which the build splits its phases:
    /// known, or the keys' own; and, for the most buckets and ranges, that of a sample
    /// at its most.
    key: (u64, u64),
}

impl<'a> Passes<'a> {
    fn new(lengths: &'a KeyLengths, sample: Sampled, layout: Layout, anywhere: bool) -> Self {
        let sampled = match sample {
            Sampled::Keys { keys, bytes } => (keys, bytes),
            _ if anywhere => (lengths.keys(), lengths.bytes()),
            _ => lengths.share(1 << SAMPLE_BITS),
        };
        let key = match sample {
            Sampled::Keys { keys, bytes } => {
                let key = sampled_key(keys, bytes);
                (key, key)
            }
            _ => (lengths.mean(), sampled.1.div_ceil(sampled.0.max(1))),
        };
        Self {
            lengths,
            sample,
            layout,
            anywhere,
            sampled,
            key,
        }
    }

    /// Bytes the sample holds.
    fn sample_bytes(&self) -> u64 {
        sample_bytes(self.sampled.0, self.sampled.1)
    }

    /// How tasks of `task` bytes split the phases: the most buckets of phase C and the
    /// most keys of the sample between two of them, the most ranges of phase D and the
    /// most keys of one, to the power of two above. The counts of buckets and ranges
    /// only grow as the task shrinks, and the keys of each only shrink.
    fn split(&self, task: u64) -> [u64; 4] {
        let (keys, sampled) = (self.lengths.keys(), self.sampled.0);
        let (key, longest) = self.key;
        [
            order_buckets(sampled, longest, task),
            sampled.div_ceil(order_buckets(sampled, key, task)),
            keys.div_ceil(range_records(longest, task)).max(1),
            keys.min(range_records(key, task).next_power_of_two()),
        ]
    }

    /// The most the passes hold with phase C in `buckets` buckets, `between` keys of the
    /// sample between two of them, and phase D in `ranges` ranges of at most
    /// `range_keys` keys ([`split`](Self::split)).
    fn held(&self, [buckets, between, ranges, range_keys]: [u64; 4]) -> u64 {
        let lengths = self.lengths;
        let keys = lengths.keys();
        let placed = |parts: u64| {
            if self.anywhere {
                (keys, lengths.bytes())
            } else {
                lengths.share(parts)
            }
        };
        let (sampled, sampled_bytes) = self.sampled;
        let sample = self.sample_bytes();
        let finish = SKETCHED_BASE
            + SKETCH_BYTES
            + widen(READ_WINDOW)
            + KeyTable::bytes_for(sampled, sampled_bytes).1
            + sample;
        // Phase B: the parts of each unit solved, the keys sent to their buckets. The
        // fewer parts a smaller sample gives make the larger units.
        let bits = self.sample.bits();
        let fewest = bits.unwrap_or(part_bits_range(keys).0);
        let (parts, units) = (1_u64 << fewest, 1_u64 << fewest.min(FINE_BITS));
        let per_unit = parts / units;
        let part_keys = if self.anywhere {
            keys
        } else {
            above(keys / parts).min(keys)
        };
        let held =
            sample + buckets * widen(WRITE_BUFFER + BUCKET_SMALL) + hashed_resident(keys, bits);
        let (unit_keys, unit_bytes) = placed(units);
        let part_keys = u32::try_from(part_keys).unwrap_or(u32::MAX);
        let header = widen(located_header(IdOrder::FirstAppearance, None));
        let (table, growing) = KeyTable::bytes_for(unit_keys, unit_bytes);
        let solved = unit_keys * 16
            + per_unit * 24
            + Part::solver_bytes(part_keys)
            + per_unit * Part::bytes_for(part_keys)
            + unit_keys * header
            + unit_bytes
            + (buckets + 1) * 32
            + per_unit * 12;
        let unit = (widen(READ_WINDOW) + growing).max(table + solved);
        // Phase C: each bucket sorted, its ids given, its records sent to phase D's ranges;
        // its keys are read, and written once more. A bucket holds the keys between two
        // keys of the sample, 1,024 times the most the mean of that count is.
        let writers = (ranges + 4) * widen(WRITE_BUFFER);
        let bucket_keys = if self.anywhere {
            keys
        } else {
            (mean_at_most(between) << SAMPLE_BITS).min(keys)
        };
        let bucket = bucket_keys * (header + widen(size_of::<Located<'_>>()) + 16)
            + 2 * lengths.longest(bucket_keys)
            + ranges * 32
            + widen(MAX_KEY_BYTES)
            + (1 << 12);
        // Phase D: each range of records loaded and placed. Its records hold the keys
        // in the slot-ordered layout alone.
        let range_bytes = match self.layout {
            Layout::Split => range_keys * 8,
            Layout::SlotOrdered => range_keys * 12 + lengths.longest(range_keys),
        };
        let range = range_bytes * 3 + (1 << 16);
        finish
            .max(held + unit)
            .max(held + writers + bucket.max(range))
    }

    /// The least room from which the passes fit in every room. More room makes larger
    /// tasks, and a larger bucket may hold more of the longest keys: the passes may fit
    /// a room and not a larger one, so the rooms are tried from the largest task down,
    /// one run of tasks that split the phases alike at a time, to the first that does
    /// not hold what its tasks take.
    fn least(&self) -> u64 {
        let sample = self.sample_bytes();
        let mut task = TASK_MOST;
        // Every room from here fits.
        let mut fits_from = u64::MAX;
        loop {
            let split = self.split(task);
            let needs = self.held(split);
            // The least task that splits the phases as `task` does.
            let (mut low, mut high) = (TASK_LEAST, task);
            while low < high {
                let mid = low + (high - low) / 2;
                if self.split(mid) == split {
                    high = mid;
                } else {
                    low = mid + 1;
                }
            }
            // The least room whose tasks are of `low` bytes or more.
            let from = if low == TASK_LEAST {
                0
            } else {
                sample + 8 * low
            };
            if needs > from {
                return needs.min(fits_from);
            }
            fits_from = from;
            task = low - 1;
        }
    }
}

/// Invalid keys kept as examples (the ones at the smallest positions).
const MAX_EXAMPLES: usize = 16;
/// Hash seeds whose build may fail before [`DictionaryError::NoHashFunction`].
const MAX_SEEDS: u64 = 8;
/// Seeds whose sketch of the distinct keys may disagree with their sample before the
/// build is planned from every key read, with the next seed ([`build_dictionary`]).
const SKETCH_SEEDS: u64 = 3;
/// A dense integer dictionary is a bitmap of `max + 1` bits; it is used only when that
/// is at most this many bits per key — 8 bytes, below the 12.3 bytes per key of the
/// hashed form of 8-byte keys (key, slot to id, hash function).
pub(crate) const DENSE_BITS_PER_KEY: u64 = 64;

/// Choices made when a dictionary is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BuildOptions {
    /// How dense ids, and with them graph order, are assigned.
    pub order: IdOrder,
    /// How the arrays behind a look-up are arranged.
    pub layout: Layout,
    /// The kind of the keys, instead of detecting it (`ids="string"` is
    /// `Some(KeyKind::Bytes)`).
    pub kind: Option<KeyKind>,
    /// Whether integer keys in sorted order may be collected in a bitmap (then kept as
    /// a rank bitmap when they are dense enough). [`build_dictionary`] turns it off
    /// and starts again when a key is outside `0..2^32`.
    pub dense: bool,
    /// Seed of the key hash. A build that meets two keys with the same 128-bit hash, or
    /// a part no pilot can solve (never seen; possible only with crafted input), is
    /// retried by [`build_dictionary`] with the next seed.
    pub hash_seed: u64,
    /// An upper bound on the distinct keys of the input, when the caller knows one
    /// from the input alone (a text of `b` bytes holds at most `b / 2 + 1` keys: two per
    /// row, a row being at least `0 0` and a line end). A bitmap is kept only when the
    /// largest key is below 64 times the keys, so a key at or above 64 times this
    /// bound can only end in the hashed form: the bitmap stops there, and the hashed
    /// form is built at any budget. Until then the bitmap holds at most 64 bits, 8
    /// bytes, per key of the bound.
    pub max_keys: Option<u64>,
}

impl Default for BuildOptions {
    fn default() -> Self {
        Self {
            order: IdOrder::Natural,
            layout: Layout::Split,
            kind: None,
            dense: true,
            hash_seed: 0,
            max_keys: None,
        }
    }
}

impl BuildOptions {
    /// These options with `order`.
    #[must_use]
    pub fn with_order(mut self, order: IdOrder) -> Self {
        self.order = order;
        self
    }

    /// These options with `layout`.
    #[must_use]
    pub fn with_layout(mut self, layout: Layout) -> Self {
        self.layout = layout;
        self
    }

    /// These options with the kind given instead of detected.
    #[must_use]
    pub fn with_kind(mut self, kind: KeyKind) -> Self {
        self.kind = Some(kind);
        self
    }
}

/// An input that can be read in chunks, possibly in parallel and more than once.
///
/// Chunk boundaries are a property of the input (a file's blocks, a table's row
/// groups), not of the machine. Positions name where each key was seen: any `u64` that
/// increases along the input (a byte offset, or `2 * row + column`). "First appearance"
/// is the smallest position; two different keys at the same position are ordered by
/// key.
pub trait KeySource: Sync {
    /// The Arrow type of the identifier column.
    fn column(&self) -> IdColumnType;

    /// Number of chunks.
    fn chunks(&self) -> usize;

    /// Called before each read of the chunks, which may hold memory while it lasts.
    ///
    /// # Errors
    ///
    /// [`DictionaryError::Budget`] if that memory does not fit.
    fn begin(&self) -> Result<(), DictionaryError> {
        Ok(())
    }

    /// Called after each read of the chunks begun by [`begin`](Self::begin), whatever
    /// its outcome: the memory it held can be given back.
    fn end(&self) {}

    /// Called once every chunk is read and its distinct keys are collected, before
    /// their dictionary is built, with what the read found of them. Called once more,
    /// with what holds whatever the keys ([`Collected::sure`]), when the build then fails
    /// on its budget after `keys` gave figures that rest on the keys' hashes
    /// ([`Collected::likely`]). When the budget did not hold the bitmap of integer keys
    /// beside the chunks read, the keys are read again and counted without it, and
    /// `keys` gives what they take in a budget that holds it: the build then ends in the
    /// bitmap's refusal, unless an error from here ends it first. A key the bitmap
    /// cannot hold ends the count: the keys are read once more, for the hashed form.
    ///
    /// # Errors
    ///
    /// Any error, which ends the build there.
    fn collected(&self, keys: &Collected) -> Result<(), DictionaryError> {
        let _ = keys;
        Ok(())
    }

    /// Calls `f` with the position and the key of every identifier of chunk `chunk`, in
    /// input order.
    ///
    /// It must not use [`everygraph_core::par`] itself: the chunk is already one task
    /// of a parallel loop that holds a [`Worker`] while it runs, and a nested parallel
    /// call would let this thread start another chunk meanwhile. (Should it happen,
    /// [`Collector::worker`] does not wait for a worker the same thread holds: it asks
    /// the budget for one more, or fails with [`DictionaryError::Budget`]; and a bitmap
    /// that asks the workers for their room does not wait for the room of a worker the
    /// same thread holds: its block may be refused.)
    ///
    /// # Errors
    ///
    /// The input could not be read, or `f` failed (its error is passed through).
    fn read_chunk(
        &self,
        chunk: usize,
        f: &mut dyn FnMut(u64, Key<'_>) -> Result<(), DictionaryError>,
    ) -> Result<(), DictionaryError>;
}

/// Keys that did not fit the column's kind: invalid rows (`design/DECISIONS.md`,
/// "Identifier columns"). They are left out of the dictionary; a look-up of one finds
/// nothing. The reader reports them with their lines.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InvalidKeys {
    /// How many were met.
    pub count: u64,
    /// The first ones by position (at most 16), with the key shortened to 64 bytes.
    pub first: Vec<InvalidKey>,
}

/// One key that did not fit the column's kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidKey {
    /// Where it was seen.
    pub position: u64,
    /// The key (its first 64 bytes, as text).
    pub key: String,
}

impl InvalidKeys {
    fn add(&mut self, position: u64, key: Key<'_>) {
        self.count += 1;
        let full = self.first.len() >= MAX_EXAMPLES;
        if full && self.first.last().is_some_and(|l| l.position <= position) {
            return;
        }
        let key = match key {
            Key::Int(v) => v.to_string(),
            Key::UInt(v) => v.to_string(),
            Key::Bytes(b) => String::from_utf8_lossy(&b[..b.len().min(64)]).into_owned(),
        };
        let at = self.first.partition_point(|k| k.position <= position);
        self.first.insert(at, InvalidKey { position, key });
        self.first.truncate(MAX_EXAMPLES);
    }

    fn merge(&mut self, other: &Self) {
        self.count += other.count;
        self.first.extend(other.first.iter().cloned());
        self.first
            .sort_by(|a, b| (a.position, &a.key).cmp(&(b.position, &b.key)));
        self.first.truncate(MAX_EXAMPLES);
    }
}

/// What [`Worker::add`] did with a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Added {
    /// The key is in the dictionary.
    Kept,
    /// The key does not fit the column's kind: an invalid row, left out and counted.
    Invalid,
}

/// A dictionary and what its build left out.
#[derive(Debug)]
#[non_exhaustive]
pub struct Built<'a, S> {
    /// The dictionary.
    pub dictionary: Dictionary<'a, S>,
    /// The keys that were invalid rows.
    pub invalid: InvalidKeys,
}

/// Builds the dictionary of `source`: chooses the key kind from the first
/// [`SAMPLE_SIZE`](super::SAMPLE_SIZE) keys (unless the options give it), reads every
/// chunk in parallel through a [`Collector`], and builds. A key that does not fit the
/// kind is an invalid row, reported in [`Built::invalid`]. When two keys collide on
/// their 128-bit hash or a part cannot be solved, the build is repeated with the next
/// hash seed. The ids and the sections are the same at any thread count and any budget:
/// the bitmap of dense integer keys is chosen from the keys alone, and a budget that
/// cannot hold it is refused, never answered with the hashed form (DESIGN D14): once
/// the keys are read again and counted, so that the source is told what the bitmap
/// takes ([`KeySource::collected`]).
///
/// # Errors
///
/// [`DictionaryError::Budget`] when even the smallest working set does not fit the
/// accountant's budget (a bitmap's names the most it takes for the keys counted),
/// [`DictionaryError::TooManyNodes`] at 2^32 distinct keys,
/// [`DictionaryError::NoHashFunction`] when every seed failed, and read, scratch and
/// input errors.
pub fn build_dictionary<'a, Sc: Scratch>(
    source: &dyn KeySource,
    options: &BuildOptions,
    accountant: &'a dyn MemoryAccountant,
    scratch: &'a Sc,
) -> Result<Built<'a, Sc::Source>, DictionaryError> {
    let column = source.column();
    let (kind, sample_dense) = match options.kind {
        Some(kind) if kind.fits_column(column) => (kind, true),
        Some(_) => {
            return Err(DictionaryError::Unsupported(
                "the kind given does not fit the column",
            ));
        }
        None => {
            source.begin()?;
            let detected = detect_from(source);
            source.end();
            detected?
        }
    };
    let mut options = *options;
    options.kind = Some(kind);
    options.dense = options.dense && sample_dense;
    // What the source was told of the keys collected, the seeds whose sketch disagreed
    // with its sample, and the seeds whose build failed.
    let mut told: Option<Collected> = None;
    let (mut disagreed, mut failed) = (0, 0);
    // The refusal of a bitmap that the budget did not hold while the keys were read.
    let mut bitmap_refused = None;
    loop {
        let mut collector = Collector::new(column, kind, &options, accountant, scratch)?;
        if bitmap_refused.is_some() {
            collector.count();
        }
        match collect(source, &mut collector) {
            Ok(()) => {}
            // A key outside 0..2^32: the hashed form, which gives the same ids. One met
            // in a count of the keys of a refused bitmap ends the bitmap in any budget:
            // the keys are read once more, for the hashed form.
            Err(DictionaryError::NotDense) if options.dense || collector.counts() => {
                options.dense = false;
                bitmap_refused = None;
                continue;
            }
            // The budget does not hold the bitmap beside the blocks read. The keys are
            // read again to count them, as those of a hashed form are but for the
            // tables, which keep the sample alone, and in a set that makes no bitmap:
            // a larger budget that holds the bitmap is then named from what they give.
            Err(DictionaryError::Budget(e)) if told.is_none() && e.purpose == BITMAP => {
                options.dense = false;
                bitmap_refused = Some(e);
                continue;
            }
            Err(e) => return Err(e),
        }
        let (read, hashed) = (collector.read(), collector.dense.is_none());
        // The bitmap that was refused, which holds every key counted: their form, and
        // what the set of them holds, when the budget held the tables that count it.
        let refused = bitmap_refused.take().zip(collector.largest());
        let counted = collector.counted();
        let formed = |keys: Collected| match refused {
            Some((_, largest)) => keys.in_bitmap(largest, counted),
            None => keys,
        };
        let distinct = match collector.finish() {
            Ok(distinct) => distinct,
            // The sample did not fit: the source is told the keys read.
            Err(e @ DictionaryError::Budget(_)) if told.is_none() && hashed => {
                let read = formed(Collected::of_read(read, options.layout));
                source.collected(&read)?;
                return Err(replanned(source, Some(&read), e, accountant));
            }
            Err(e) => return Err(replanned(source, told.as_ref(), e, accountant)),
        };
        if let Some((refusal, largest)) = refused {
            // A sketch that disagrees with its sample is not read again: the bitmap of
            // a larger budget counts the keys itself.
            let keys = distinct.collected();
            let keys = formed(if keys.agrees { keys } else { keys.sure() });
            drop(distinct);
            source.collected(&keys)?;
            // A source that takes what it is told leaves the bitmap's refusal, which
            // names what the bitmap takes: at the most, when it was not counted.
            let most = counted.map_or_else(
                || DenseBits::bytes_at_most(keys.keys, largest),
                |set| set.filled,
            );
            let most = InsufficientBudget::new(BITMAP, most, refusal.available);
            let refusal = DictionaryError::Budget(refusal);
            return Err(match replanned(source, Some(&keys), refusal, accountant) {
                DictionaryError::Budget(e) if e.purpose == BITMAP => DictionaryError::Budget(most),
                told => told,
            });
        }
        if told.is_none() {
            let collected = distinct.collected();
            let collected = if disagreed == SKETCH_SEEDS {
                collected.sure()
            } else if collected.agrees {
                collected
            } else {
                // Keys chosen against this seed's hash: read again with the next one;
                // after `SKETCH_SEEDS` such seeds, planned from every key read and
                // built with a seed none of them is.
                disagreed += 1;
                options.hash_seed = options.hash_seed.wrapping_add(1);
                continue;
            };
            source.collected(&collected)?;
            told = Some(collected);
        }
        let invalid = distinct.invalid().clone();
        match distinct.build() {
            Ok(dictionary) => {
                return Ok(Built {
                    dictionary,
                    invalid,
                });
            }
            Err(
                DictionaryError::HashCollision
                | DictionaryError::Unsolvable
                | DictionaryError::Uneven,
            ) => {
                failed += 1;
                if failed == MAX_SEEDS {
                    return Err(DictionaryError::NoHashFunction { seeds: failed });
                }
                options.hash_seed = options.hash_seed.wrapping_add(1);
            }
            Err(e) => return Err(replanned(source, told.as_ref(), e, accountant)),
        }
    }
}

/// `failed`, an error of a build whose source was `told` of its keys collected, the build
/// having given back all it held of `accountant`. When the budget was refused and what
/// `told` gave rests on the keys' hashes, which keys chosen against them can break, the
/// source is told again what holds whatever the keys ([`Collected::sure`]), and that
/// the passes need more than the room they failed in: what they held of it and what
/// they were refused. A budget that does not hold that is refused there, and that
/// refusal stands in place of `failed`.
fn replanned(
    source: &dyn KeySource,
    told: Option<&Collected>,
    failed: DictionaryError,
    accountant: &dyn MemoryAccountant,
) -> DictionaryError {
    match (&failed, told) {
        (DictionaryError::Budget(refused), Some(told)) if told.likely() => {
            let short = refused.needed.saturating_sub(refused.available);
            let sure = Collected {
                failed_below: accountant.available().saturating_add(short),
                ..told.sure()
            };
            source.collected(&sure).err().unwrap_or(failed)
        }
        _ => failed,
    }
}

/// The kind of the column, from its first keys, and whether those keys allow the
/// bitmap (integers in `0..2^32`). The keys are looked at as they are read, not kept.
fn detect_from(source: &dyn KeySource) -> Result<(KeyKind, bool), DictionaryError> {
    let column = source.column();
    let mut detector = Detector::new(column);
    // Whether every key that is an integer is in `0..2^32`.
    let mut dense = true;
    for chunk in 0..source.chunks() {
        let r = source.read_chunk(chunk, &mut |_, key| {
            if detector.is_full() {
                return Err(DictionaryError::NotDense);
            }
            detector.add(key);
            let mut buf = [0_u8; MAX_FIXED_WIDTH];
            dense &= KeyKind::Integers
                .normalize(column, key, &mut buf)
                .is_none_or(|n| dense_index(column, n).is_some());
            Ok(())
        });
        match r {
            Ok(()) => {}
            Err(DictionaryError::NotDense) if detector.is_full() => break,
            Err(e) => return Err(e),
        }
    }
    let kind = detector.kind();
    Ok((kind, dense && kind == KeyKind::Integers))
}

fn collect<Sc: Scratch>(
    source: &dyn KeySource,
    collector: &mut Collector<'_, Sc>,
) -> Result<(), DictionaryError> {
    source.begin()?;
    // A count takes its set from what the source leaves of the budget.
    if let Some(counting) = &mut collector.counting {
        counting.set = DenseBits::counting(collector.accountant).ok();
    }
    let collector = &*collector;
    let stop = AtomicBool::new(false);
    // The error of the first chunk that failed: one slot, however many chunks there are.
    let failed: Mutex<Option<(usize, DictionaryError)>> = Mutex::new(None);
    par::for_each_range(source.chunks(), NonZeroUsize::MIN, |r| {
        if stop.load(Ordering::Relaxed) {
            return;
        }
        let result = collector.worker().and_then(|mut worker| {
            source.read_chunk(r.start, &mut |pos, key| worker.add(pos, key).map(|_| ()))
        });
        if let Err(e) = result {
            stop.store(true, Ordering::Relaxed);
            let mut failed = lock(&failed);
            if failed.as_ref().is_none_or(|(chunk, _)| r.start < *chunk) {
                *failed = Some((r.start, e));
            }
        }
    });
    source.end();
    let failed = failed.into_inner().unwrap_or_else(PoisonError::into_inner);
    failed.map_or(Ok(()), |(_, e)| Err(e))
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl<W: Write> Pool<'_, W> {
    /// Counts out a worker that ends before the pass does, keeping its invalid keys.
    fn end(&mut self, st: &WorkerState<'_, W>) {
        self.invalid.merge(&st.invalid);
        self.created -= 1;
        self.keeping -= u64::from(st.keep.is_some());
    }
}

/// The index of no run: what the first run of a worker names as the run before it.
const NO_RUN: u64 = u64::MAX;

/// What a worker spilled: its runs in one scratch file, their sampled records in
/// another. A pass makes two files a worker, however many keys it reads and however
/// often a table is spilled: the system holds memory for every file, which no ledger
/// counts.
struct Spilled<W: Write> {
    runs: Spill<W>,
    /// Where the index of the last run starts.
    last: u64,
    /// The sampled records of each run: how many there are depends on how duplicate
    /// keys spread over runs, so they are not held in memory.
    sample: Spill<W>,
}

/// What a worker holds between its uses: its table, its memory and what it spilled.
struct WorkerState<'a, W: Write> {
    table: KeyTable,
    /// The table's memory, never below [`TABLE_BASE`].
    credit: Credit<'a>,
    /// What a spill needs ([`FLUSH_BYTES`]), held throughout.
    _flush: Reservation<'a>,
    /// The worker's scratch files, made when it first spills.
    spilled: Option<Spilled<W>>,
    /// The worker's sketch of its distinct keys, and its memory.
    sketch: (KeySketch, Reservation<'a>),
    invalid: InvalidKeys,
    /// The largest key read, in a count of the keys of a refused bitmap.
    largest: Option<u32>,
    /// Whether this is a worker of a bitmap beyond those the first base holds.
    beyond: bool,
    /// What such a worker keeps of the budget ([`BITMAP_WORKER`]) while it holds
    /// anything: until it ends, or gives its room for the bitmap
    /// ([`Collector::give_room`]).
    keep: Option<Reservation<'a>>,
}

struct Pool<'a, W: Write> {
    idle: Vec<WorkerState<'a, W>>,
    created: u64,
    /// The most workers there can be.
    cap: u64,
    /// The first worker's base, until that worker is made.
    first: Option<Reservation<'a>>,
    /// The workers of a bitmap beyond those the first base holds that keep room
    /// ([`WorkerState::keep`]).
    keeping: u64,
    /// Whether the bitmap asked for their room ([`Collector::give_room`]): they end as
    /// they are returned, and no other is made.
    gave: bool,
    /// The rooms kept by workers that threads waiting in [`Collector::give_room`] hold:
    /// they come back only once their thread stops waiting.
    held_waiting: u64,
    /// The waits of [`Collector::give_room`] that ended: a wait ends for every thread
    /// in it at once.
    waits_ended: u64,
    /// The invalid keys of the workers given up since.
    invalid: InvalidKeys,
}

/// The distinct-key pass: gathers the keys of one input from any number of threads,
/// each through a [`Worker`], spilling to the scratch whenever their tables reach the
/// budget. A worker appends every run it spills to one scratch file of its own.
///
/// At most `available budget / (32 × 352 KiB)` workers exist — one per 11 MiB, 1 to
/// 1,024. The first one's base is reserved when the collector is made, the others' are
/// asked of the budget as threads need them, so a build fits a budget with one worker
/// whatever the number of threads: a thread that finds every worker in use and no room
/// for another waits for one (a native thread pool only; without threads there is one
/// worker and no wait). The workers of a bitmap keep no table: 53 of them share the
/// first one's base, and each one more, up to 1,024, takes 6 KiB of the budget while it
/// has them. When the bitmap then lacks room for a block, these end, the idle ones at
/// once and the others with the chunks they read, each keeping its room until then,
/// and the block waits for them: none keeps room the bitmap needs, and none holds
/// anything outside its room.
pub struct Collector<'a, Sc: Scratch> {
    column: IdColumnType,
    kind: KeyKind,
    order: IdOrder,
    layout: Layout,
    seed: u64,
    accountant: &'a dyn MemoryAccountant,
    scratch: &'a Sc,
    pool: Mutex<Pool<'a, Sc::Writer>>,
    returned: Condvar,
    /// What each worker after the first reserves for the whole pass: a bitmap's workers
    /// nothing.
    base: u64,
    dense: Option<DenseBits<'a>>,
    /// Keys at or above this end the bitmap ([`BuildOptions::max_keys`]).
    dense_limit: u64,
    /// Whether more than one worker was made: threads then share the bitmap.
    shared: AtomicBool,
    /// The pass counts the keys of a bitmap that the budget refused: the workers
    /// follow the largest key ([`Collector::largest`]), end at one the bitmap does not
    /// hold, and keep in their tables the keys of the sample alone: the count needs no
    /// other, and a table of every key would write every key read to the scratch. The
    /// keys are set in a set that counts ([`DenseBits::counting`]) while the budget
    /// holds it.
    counting: Option<Counting<'a>>,
}

/// The count of the keys of a refused bitmap.
struct Counting<'a> {
    /// The set that counts, made once the source holds what it reads in, if the budget
    /// then held its first block.
    set: Option<DenseBits<'a>>,
    /// Whether the budget refused it a block: it then counts no more.
    refused: AtomicBool,
}

impl<Sc: Scratch> std::fmt::Debug for Collector<'_, Sc> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Collector")
            .field("column", &self.column)
            .field("kind", &self.kind)
            .field("order", &self.order)
            .field("workers", &lock(&self.pool).cap)
            .finish_non_exhaustive()
    }
}

/// The runs one worker spilled, one after the other in one scratch file. A run is its
/// records grouped by fine partition, then its index: `FINE + 1` `u64` offsets in the
/// file, where each partition starts and the last one ends, and the offset of the index
/// of the run before it ([`NO_RUN`] in the first). The indexes are kept in the scratch,
/// not in memory: what is held of the runs does not grow with them.
struct Runs<S> {
    source: S,
    /// Where the index of the last run starts.
    last: u64,
}

impl<S: ByteSource> Runs<S> {
    /// Calls `f` with where fine partitions `a..b` are in each run, from the last run to
    /// the first: the offset and the length.
    fn for_each_span(
        &self,
        a: usize,
        b: usize,
        mut f: impl FnMut(u64, u64) -> Result<(), DictionaryError>,
    ) -> Result<(), DictionaryError> {
        let mut index_at = self.last;
        while index_at != NO_RUN {
            let entry = |i: usize| -> Result<u64, DictionaryError> {
                let mut bytes = [0_u8; 8];
                self.source.read_at(index_at + widen(i) * 8, &mut bytes)?;
                Ok(u64::from_le_bytes(bytes))
            };
            let (first, last, before) = (entry(a)?, entry(b)?, entry(FINE + 1)?);
            if last < first || last > index_at || (before != NO_RUN && before >= index_at) {
                return Err(DictionaryError::Corrupt("run index"));
            }
            f(first, last - first)?;
            index_at = before;
        }
        Ok(())
    }
}

/// Keys whose hash has its low `SAMPLE_BITS` bits zero, with their first position.
struct Sample {
    items: Buf<(KeyHash, u64, usize, usize)>,
    arena: Buf<u8>,
}

impl Sample {
    fn key(&self, item: &(KeyHash, u64, usize, usize)) -> &[u8] {
        &self.arena[item.2..item.2 + item.3]
    }

    /// Sorts the items by the order value: the key, or the position then the key.
    fn sort(&mut self, order: IdOrder) {
        let arena = &self.arena;
        let key = |item: &(KeyHash, u64, usize, usize)| &arena[item.2..item.2 + item.3];
        match order {
            IdOrder::SortedKey => self.items.sort_unstable_by(|a, b| key(a).cmp(key(b))),
            _ => self
                .items
                .sort_unstable_by(|a, b| (a.1, key(a)).cmp(&(b.1, key(b)))),
        }
    }

    /// `buckets - 1` order values that cut the sample, sorted, into `buckets` equal
    /// ranges.
    fn splitters(&self, buckets: usize) -> Vec<Splitter<'_>> {
        let mut out: Vec<Splitter<'_>> = (1..buckets)
            .map(|b| {
                let item = &self.items[b * self.items.len() / buckets];
                Splitter {
                    pos: item.1,
                    key: self.key(item),
                }
            })
            .collect();
        out.dedup_by(|b, a| a.pos == b.pos && a.key == b.key);
        out
    }
}

/// Bytes a sample of `items` entries and `arena` key bytes holds.
fn sample_bytes(items: u64, arena: u64) -> u64 {
    items * widen(size_of::<(KeyHash, u64, usize, usize)>()) + arena
}

/// Calls `f` with the hash, position and key of every record of `source` in
/// `start..start + len`, read through `window` (records of a run or of its sample).
fn for_each_record(
    source: &dyn ByteSource,
    start: u64,
    len: u64,
    fixed: Option<usize>,
    window: &mut [u8],
    mut f: impl FnMut(KeyHash, u64, &[u8]) -> Result<(), DictionaryError>,
) -> Result<(), DictionaryError> {
    let truncated = || DictionaryError::Corrupt("truncated run");
    let end = start + len;
    let mut next = start;
    let mut have = 0_usize;
    let head = 24 + if fixed.is_none() { 4 } else { 0 };
    loop {
        let take = index((end - next).min(widen(window.len() - have)));
        source.read_at(next, &mut window[have..have + take])?;
        next += widen(take);
        have += take;
        let mut at = 0;
        while have - at >= head {
            let r = &window[at..have];
            let key_len = fixed.unwrap_or_else(|| usize_of(u32_at(r, 24)));
            if key_len > MAX_KEY_BYTES {
                return Err(truncated());
            }
            if r.len() < head + key_len {
                break;
            }
            let hash = KeyHash {
                hi: u64_at(r, 0),
                lo: u64_at(r, 8),
            };
            f(hash, u64_at(r, 16), &r[head..head + key_len])?;
            at += head + key_len;
        }
        window.copy_within(at..have, 0);
        have -= at;
        if next == end {
            return if have == 0 { Ok(()) } else { Err(truncated()) };
        }
    }
}

impl<'a, Sc: Scratch> Collector<'a, Sc> {
    /// A collector for keys of `kind` from a column of type `column`. With
    /// `options.dense`, integer keys in sorted order are collected in a bitmap; a key
    /// outside `0..2^32` then makes [`Worker::add`] fail with
    /// [`DictionaryError::NotDense`], and the pass must start again without it.
    ///
    /// # Errors
    ///
    /// [`DictionaryError::Budget`] if the first worker's base does not fit the budget.
    pub fn new(
        column: IdColumnType,
        kind: KeyKind,
        options: &BuildOptions,
        accountant: &'a dyn MemoryAccountant,
        scratch: &'a Sc,
    ) -> Result<Self, DictionaryError> {
        let order = options.order.resolve(kind);
        let dense_limit = bitmap_limit(options.max_keys);
        let dense = if options.dense && kind == KeyKind::Integers && order == IdOrder::SortedKey {
            Some(DenseBits::new(accountant)?)
        } else {
            None
        };
        let (cap, first, base) = match dense {
            Some(_) => (MAX_WORKERS, WORKER_BASE, 0),
            None => (
                worker_cap(accountant.available()),
                SKETCHED_BASE,
                SKETCHED_BASE,
            ),
        };
        let first = Reservation::new(accountant, DISTINCT_KEYS, first)?;
        Ok(Self {
            column,
            kind,
            order,
            layout: options.layout,
            seed: options.hash_seed,
            accountant,
            scratch,
            pool: Mutex::new(Pool {
                idle: Vec::new(),
                created: 0,
                cap,
                first: Some(first),
                keeping: 0,
                gave: false,
                held_waiting: 0,
                waits_ended: 0,
                invalid: InvalidKeys::default(),
            }),
            returned: Condvar::new(),
            base,
            dense,
            dense_limit,
            shared: AtomicBool::new(false),
            counting: None,
        })
    }

    /// From here on the pass counts the keys of a bitmap that the budget refused.
    fn count(&mut self) {
        self.counting = Some(Counting {
            set: None,
            refused: AtomicBool::new(false),
        });
    }

    fn counts(&self) -> bool {
        self.counting.is_some()
    }

    /// What the set of the keys counted holds, when the budget held the set that counts
    /// them to the end; the set is given back.
    fn counted(&mut self) -> Option<SetBytes> {
        let counting = self.counting.take()?;
        let set = counting.set.filter(|_| !counting.refused.into_inner())?;
        Some(set.counted())
    }

    /// A worker for the calling thread: an idle one, the first one, a new one while
    /// fewer than the collector's limit exist and the budget has room for its base, or
    /// else the next one returned (this waits). A thread that already holds one of this
    /// collector's workers never waits — its own worker could only come back through it
    /// — but gets one more, with a base asked of the budget.
    ///
    /// # Errors
    ///
    /// [`DictionaryError::Budget`] only in that nested case, when the budget cannot
    /// give the extra base; the first worker's base was reserved by
    /// [`Collector::new`].
    pub fn worker(&self) -> Result<Worker<'_, 'a, Sc>, DictionaryError> {
        let me = std::ptr::from_ref(self).addr();
        let nested = HOLDING.with(|h| h.borrow().iter().any(|&(c, _)| c == me));
        let mut pool = lock(&self.pool);
        let (base, keep) = loop {
            if let Some(state) = pool.idle.pop() {
                drop(pool);
                return Ok(self.lend(state));
            }
            if let Some(first) = pool.first.take() {
                pool.created += 1;
                break (first, None);
            }
            let beyond = self.dense.is_some() && pool.created >= BITMAP_WORKERS;
            let reserve = |bytes| Reservation::new(self.accountant, DISTINCT_KEYS, bytes);
            if pool.created < pool.cap
                && let Ok(keep) = beyond.then(|| reserve(BITMAP_WORKER)).transpose()
                && let Ok(base) = reserve(self.base)
            {
                pool.created += 1;
                pool.keeping += u64::from(beyond);
                self.shared.store(true, Ordering::Relaxed);
                break (base, keep);
            }
            if nested {
                drop(pool);
                self.shared.store(true, Ordering::Relaxed);
                break (reserve(self.base)?, None);
            }
            pool = self
                .returned
                .wait(pool)
                .unwrap_or_else(PoisonError::into_inner);
        };
        let mut base = base;
        let (flush, sketch) = match self.dense {
            None => (
                base.split_off(FLUSH_BYTES),
                (KeySketch::new(), base.split_off(SKETCH_BYTES)),
            ),
            Some(_) => (base.split_off(0), (KeySketch::default(), base.split_off(0))),
        };
        Ok(self.lend(WorkerState {
            table: KeyTable::new(self.accountant.pages()),
            credit: Credit::from_reservation(base),
            _flush: flush,
            spilled: None,
            sketch,
            invalid: InvalidKeys::default(),
            largest: None,
            beyond: keep.is_some(),
            keep,
        }))
    }

    /// Asks the workers of a bitmap beyond those the first base holds for their room,
    /// when the bitmap lacked room for a block, and waits until none keeps any but
    /// those the waiting threads hold. No such worker is made from here on. The idle ones end
    /// now; the others as they are returned, with the chunk they read, each with its
    /// room until then; `st`, the caller's, gives its invalid keys to the pool and its
    /// room now, and holds nothing from here. Says whether there was any room, given
    /// back now or before: a block may have been refused just before another thread
    /// asked.
    ///
    /// A worker a waiting thread holds besides its `st` (a parallel call nested in
    /// [`KeySource::read_chunk`]) is returned only once its thread stops waiting: its
    /// room is not waited for, and the block may then be refused again. The wait ends
    /// for all the threads in it at once, so that none waits again for the room of
    /// one that has left.
    fn give_room(&self, st: &mut WorkerState<'a, Sc::Writer>) -> bool {
        let me = std::ptr::from_ref(self).addr();
        let mut pool = lock(&self.pool);
        if pool.keeping == 0 {
            return pool.gave;
        }
        pool.gave = true;
        pool.cap = BITMAP_WORKERS;
        let (ended, idle) = std::mem::take(&mut pool.idle)
            .into_iter()
            .partition(|st| st.beyond);
        pool.idle = idle;
        for st in ended {
            pool.end(&st);
        }
        if st.keep.take().is_some() {
            held_here(me, true, Some(false));
            pool.keeping -= 1;
            pool.invalid.merge(&std::mem::take(&mut st.invalid));
            // The last room may be this one: for the threads that wait for it.
            self.returned.notify_all();
        }
        let mine = widen(HOLDING.with(|h| h.borrow().iter().filter(|&&e| e == (me, true)).count()));
        let wait = pool.waits_ended;
        pool.held_waiting += mine;
        self.returned.notify_all();
        while pool.waits_ended == wait && pool.keeping > pool.held_waiting {
            pool = self
                .returned
                .wait(pool)
                .unwrap_or_else(PoisonError::into_inner);
        }
        if pool.waits_ended == wait {
            pool.waits_ended += 1;
            self.returned.notify_all();
        }
        pool.held_waiting -= mine;
        true
    }

    /// Sets `bit` in `dense` once more, when its block was `refused` while the workers
    /// beyond the base kept room ([`Collector::give_room`]).
    #[cold]
    fn set_again(
        &self,
        dense: &DenseBits<'a>,
        bit: u32,
        refused: DictionaryError,
        st: &mut WorkerState<'a, Sc::Writer>,
    ) -> Result<(), DictionaryError> {
        match refused {
            DictionaryError::Budget(_) if self.give_room(st) => dense.set(bit, &mut None, true),
            refused => Err(refused),
        }
    }

    fn lend(&self, state: WorkerState<'a, Sc::Writer>) -> Worker<'_, 'a, Sc> {
        let me = std::ptr::from_ref(self).addr();
        HOLDING.with(|h| h.borrow_mut().push((me, state.keep.is_some())));
        Worker {
            collector: self,
            state: Some(state),
            near: None,
        }
    }

    /// Every key the workers counted, as often as they did ([`KeySketch::read`]).
    fn read(&self) -> KeyLengths {
        let mut read = KeyLengths::default();
        for st in &lock(&self.pool).idle {
            read.merge(&st.sketch.0.read());
        }
        read
    }

    /// The largest key read, in a count of the keys of a refused bitmap.
    fn largest(&self) -> Option<u32> {
        let pool = lock(&self.pool);
        pool.idle.iter().filter_map(|st| st.largest).max()
    }

    /// Spills `st`'s table as one more run of its scratch file and empties it.
    fn flush(&self, st: &mut WorkerState<'a, Sc::Writer>) -> Result<(), DictionaryError> {
        if st.table.is_empty() {
            return Ok(());
        }
        let fixed = self.kind.width().is_some();
        st.table.group_entries_by(FINE, |e| e.hash.fine());
        let spilled = match &mut st.spilled {
            Some(spilled) => spilled,
            None => st.spilled.insert(Spilled {
                runs: Spill::new(self.scratch, "id dictionary run")?,
                last: NO_RUN,
                sample: Spill::new(self.scratch, "id dictionary sample")?,
            }),
        };
        let Spilled { runs, last, sample } = spilled;
        let mut starts = vec![runs.bytes; FINE + 1];
        // The record of the longest key, made once: grown as keys come, it would double
        // past what `FLUSH_BYTES` holds for it.
        let mut record = Vec::with_capacity(28 + MAX_KEY_BYTES);
        let mut fine = 0;
        for e in st.table.entries() {
            while fine < e.hash.fine() {
                fine += 1;
                starts[fine] = runs.bytes;
            }
            let key = st.table.key(e);
            record.clear();
            record.extend_from_slice(&e.hash.hi.to_le_bytes());
            record.extend_from_slice(&e.hash.lo.to_le_bytes());
            record.extend_from_slice(&e.pos.to_le_bytes());
            if !fixed {
                let len = u32::try_from(key.len()).expect("a key shorter than 4 GiB");
                record.extend_from_slice(&len.to_le_bytes());
            }
            record.extend_from_slice(key);
            runs.write(&record)?;
            if e.hash.lo.trailing_zeros() >= SAMPLE_BITS {
                sample.write(&record)?;
            }
        }
        while fine < FINE {
            fine += 1;
            starts[fine] = runs.bytes;
        }
        let index_at = runs.bytes;
        runs.write_le(&starts, u64::to_le_bytes)?;
        runs.write(&last.to_le_bytes())?;
        *last = index_at;
        st.table = KeyTable::new(self.accountant.pages());
        st.credit.reset();
        Ok(())
    }

    /// Ends the pass: spills what the workers hold and seals their scratch files.
    /// Every [`Worker`] must have been dropped.
    ///
    /// # Errors
    ///
    /// Scratch errors.
    pub fn finish(self) -> Result<Distinct<'a, Sc>, DictionaryError> {
        let (mut states, mut invalid) = {
            let mut pool = lock(&self.pool);
            (
                std::mem::take(&mut pool.idle),
                std::mem::take(&mut pool.invalid),
            )
        };
        let (mut runs, mut samples) = (Vec::new(), Vec::new());
        for st in &mut states {
            self.flush(st)?;
            invalid.merge(&st.invalid);
            if let Some(spilled) = st.spilled.take() {
                runs.push(Runs {
                    source: spilled.runs.seal(self.scratch)?,
                    last: spilled.last,
                });
                samples.push(spilled.sample.seal(self.scratch)?);
            }
        }
        // The workers' sketches merged into the first one's, through a buffer of one
        // sketch. A bitmap counts its keys itself: its workers give back all they hold.
        if self.dense.is_some() {
            states.clear();
        }
        let mut states = states.into_iter();
        let sketch = match states.next() {
            Some(first) => {
                let mut sketch = first.sketch;
                let _spare =
                    Reservation::new(self.accountant, "id dictionary sample", SKETCH_BYTES)?;
                let mut spare = Vec::with_capacity(sketch.0.capacity());
                for mut st in states {
                    sketch.0.merge(&mut st.sketch.0, &mut spare);
                }
                sketch.0.settle();
                sketch
            }
            None => (
                KeySketch::default(),
                Reservation::new(self.accountant, "id dictionary sample", 0)?,
            ),
        };
        // One entry per sampled key (a key spilled twice was sampled twice), with its
        // smallest position; then copied into arrays of exactly its size, so that the
        // memory held from here on depends on the input only.
        let fixed = self.kind.width();
        let mut credit = Credit::new(self.accountant, "id dictionary sample", 0)?;
        credit.require(widen(READ_WINDOW))?;
        let mut window = filled(self.accountant.pages(), READ_WINDOW, 0_u8)?;
        let mut table = KeyTable::new(self.accountant.pages());
        for run in samples {
            for_each_record(&run, 0, run.len(), fixed, &mut window, |hash, pos, key| {
                if table.insert(hash, pos, key, Some(&mut credit))? == Inserted::Full {
                    return Err(refused(self.accountant));
                }
                Ok(())
            })?;
        }
        drop(window);
        let key_bytes: usize = table.entries().iter().map(|e| table.key(e).len()).sum();
        let sample_memory = Reservation::new(
            self.accountant,
            "id dictionary sample",
            sample_bytes(widen(table.len()), widen(key_bytes)),
        )?;
        let pages = self.accountant.pages();
        let mut sample = Sample {
            items: buf(pages, table.len())?,
            arena: buf(pages, key_bytes)?,
        };
        for e in table.entries() {
            let key = table.key(e);
            sample
                .items
                .push((e.hash, e.pos, sample.arena.len(), key.len()));
            sample.arena.extend_from_slice(key);
        }
        drop(table);
        drop(credit);
        Ok(Distinct {
            column: self.column,
            kind: self.kind,
            order: self.order,
            layout: self.layout,
            seed: self.seed,
            accountant: self.accountant,
            scratch: self.scratch,
            runs,
            sample,
            _sample_memory: sample_memory,
            sketch,
            dense: self.dense.map(DenseBits::settle).transpose()?,
            invalid,
        })
    }
}

/// What one thread uses to add keys to a [`Collector`]. Dropping it hands its table
/// back to the collector for the next thread.
pub struct Worker<'c, 'a, Sc: Scratch> {
    collector: &'c Collector<'a, Sc>,
    state: Option<WorkerState<'a, Sc::Writer>>,
    /// Where this thread set its last key of a bitmap.
    near: Option<Near<'c>>,
}

impl<Sc: Scratch> std::fmt::Debug for Worker<'_, '_, Sc> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Worker").finish_non_exhaustive()
    }
}

thread_local! {
    /// A worker this thread holds: its collector (by address), and whether it keeps
    /// room ([`WorkerState::keep`]). Entries alike stand for any of their workers.
    static HOLDING: std::cell::RefCell<Vec<(usize, bool)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// Takes from this thread's [`HOLDING`] a worker of collector `me` that keeps room, or
/// not; and puts it back as `then`, if any.
fn held_here(me: usize, keeps: bool, then: Option<bool>) {
    HOLDING.with(|h| {
        let mut h = h.borrow_mut();
        if let Some(at) = h.iter().position(|&e| e == (me, keeps)) {
            h.swap_remove(at);
        }
        h.extend(then.map(|keeps| (me, keeps)));
    });
}

impl<Sc: Scratch> Drop for Worker<'_, '_, Sc> {
    fn drop(&mut self) {
        let me = std::ptr::from_ref(self.collector).addr();
        if let Some(state) = self.state.take() {
            held_here(me, state.keep.is_some(), None);
            let mut pool = lock(&self.collector.pool);
            if state.beyond && pool.gave {
                pool.end(&state);
                drop(state);
            } else {
                pool.idle.push(state);
            }
            drop(pool);
            // Every thread that waits: for a worker, or for the room of those that end.
            self.collector.returned.notify_all();
        }
    }
}

impl<'a, Sc: Scratch> Worker<'_, 'a, Sc> {
    /// Adds `key`, seen at `position`. A key that does not fit the collector's kind
    /// (or is longer than [`MAX_KEY_BYTES`]) is an invalid row: counted, not added.
    ///
    /// # Errors
    ///
    /// [`DictionaryError::NotDense`] when the collector gathers a bitmap, or counts the
    /// keys of one, and the key is outside `0..2^32`; budget and scratch errors.
    ///
    /// # Panics
    ///
    /// Never: a worker holds its state from [`Collector::worker`] until it is dropped.
    pub fn add(&mut self, position: u64, key: Key<'_>) -> Result<Added, DictionaryError> {
        let c = self.collector;
        let st = self
            .state
            .as_mut()
            .expect("a worker holds its state until dropped");
        let mut copy = [0_u8; MAX_FIXED_WIDTH];
        let Some(len) = c.kind.normalize(c.column, key, &mut copy).map(<[u8]>::len) else {
            if st.beyond && st.keep.is_none() {
                // A worker that gave its room keeps nothing: the pool takes the key.
                lock(&c.pool).invalid.add(position, key);
            } else {
                st.invalid.add(position, key);
            }
            return Ok(Added::Invalid);
        };
        // Bytes keys are their own normalized form; the others are in `copy`.
        let norm: &[u8] = match (c.kind, key) {
            (KeyKind::Bytes, Key::Bytes(b)) => b,
            _ => &copy[..len],
        };
        if let Some(dense) = &c.dense {
            let Some(bit) = dense_index(c.column, norm).filter(|&b| u64::from(b) < c.dense_limit)
            else {
                return Err(DictionaryError::NotDense);
            };
            let shared = c.shared.load(Ordering::Relaxed);
            if let Err(refused) = dense.set(bit, &mut self.near, shared) {
                c.set_again(dense, bit, refused, st)?;
            }
            return Ok(Added::Kept);
        }
        if let Some(counting) = &c.counting {
            let Some(bit) = dense_index(c.column, norm).filter(|&b| u64::from(b) < c.dense_limit)
            else {
                return Err(DictionaryError::NotDense);
            };
            st.largest = st.largest.max(Some(bit));
            if let Some(set) = &counting.set
                && !counting.refused.load(Ordering::Relaxed)
                && set.set(bit, &mut self.near, true).is_err()
            {
                counting.refused.store(true, Ordering::Relaxed);
            }
        }
        Self::insert(c, st, position, norm)?;
        Ok(Added::Kept)
    }

    /// Adds an already normalized key.
    pub(crate) fn add_normalized(
        &mut self,
        position: u64,
        norm: &[u8],
    ) -> Result<(), DictionaryError> {
        let c = self.collector;
        let st = self
            .state
            .as_mut()
            .expect("a worker holds its state until dropped");
        Self::insert(c, st, position, norm)
    }

    fn insert(
        c: &Collector<'a, Sc>,
        st: &mut WorkerState<'a, Sc::Writer>,
        position: u64,
        norm: &[u8],
    ) -> Result<(), DictionaryError> {
        let hash = KeyHash::of(norm, c.seed);
        st.sketch.0.add(hash.hi, widen(norm.len()));
        if c.counts() && hash.lo.trailing_zeros() < SAMPLE_BITS {
            return Ok(());
        }
        if st
            .table
            .insert(hash, position, norm, Some(&mut st.credit))?
            == Inserted::Done
        {
            return Ok(());
        }
        // The budget is taken (by this table or by others): spill, keep the base, retry.
        // The base holds a table for any key up to MAX_KEY_BYTES, so this succeeds.
        c.flush(st)?;
        if st
            .table
            .insert(hash, position, norm, Some(&mut st.credit))?
            == Inserted::Done
        {
            return Ok(());
        }
        Err(DictionaryError::Budget(InsufficientBudget::new(
            DISTINCT_KEYS,
            widen(norm.len()) + TABLE_BASE,
            c.accountant.available(),
        )))
    }
}

/// The distinct keys of an input, spilled; [`Distinct::build`] turns them into a
/// dictionary.
pub struct Distinct<'a, Sc: Scratch> {
    column: IdColumnType,
    kind: KeyKind,
    order: IdOrder,
    layout: Layout,
    seed: u64,
    accountant: &'a dyn MemoryAccountant,
    scratch: &'a Sc,
    /// The runs of each worker that spilled.
    runs: Vec<Runs<Sc::Source>>,
    sample: Sample,
    _sample_memory: Reservation<'a>,
    /// The sketch of the distinct keys and its memory, until the build begins.
    sketch: (KeySketch, Reservation<'a>),
    dense: Option<Settled<'a>>,
    invalid: InvalidKeys,
}

impl<Sc: Scratch> std::fmt::Debug for Distinct<'_, Sc> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Distinct")
            .field("kind", &self.kind)
            .field("run files", &self.runs.len())
            .field("invalid", &self.invalid.count)
            .finish_non_exhaustive()
    }
}

/// What the read of an input found of its distinct keys, before their dictionary is
/// built ([`KeySource::collected`]): their count and lengths, and the dictionary's form.
#[derive(Clone, Copy, Debug)]
pub struct Collected {
    keys: u64,
    lengths: KeyLengths,
    /// Every key read, as often as it was: a bound that holds whatever the keys.
    read: KeyLengths,
    /// Whether `keys` and `lengths` are a sketch's likelihood bound.
    bound: bool,
    /// Whether the sketch agreed with the sample ([`KeySketch::agrees`]).
    agrees: bool,
    /// Whether the keys of a hashed form are counted wherever they may fall, not where
    /// their hashes likely put them.
    anywhere: bool,
    /// A room the passes failed in, with what the reservation refused there lacked: they
    /// need at least this.
    failed_below: u64,
    layout: Layout,
    form: Form,
}

/// The form of a dictionary whose keys are collected.
#[derive(Clone, Copy, Debug)]
enum Form {
    /// Integer keys the bitmap holds, the largest `largest`: kept as a rank bitmap where
    /// the dense rule keeps it, else hashed, its passes sized by `sample`. Their set
    /// holds `held`.
    Dense {
        largest: Option<u32>,
        held: Held,
        sample: Sampled,
    },
    /// Hashed, its passes sized by `sample`.
    Hashed { sample: Sampled },
}

/// What the set of integer keys holds, as it is known.
#[derive(Clone, Copy, Debug)]
enum Held {
    /// The set, which counted its keys.
    Set(SetBytes),
    /// The budget refused the set while the keys were read, and they were read again
    /// into a set that counts: what the set of them holds, their count a sketch's.
    Counted(SetBytes),
    /// The budget refused that set too: what that many keys can take at the most
    /// ([`DenseBits::bytes_at_most`]).
    AtMost,
}

impl Collected {
    /// The figures of the keys read, `read`, in the hashed form in `layout`, when the
    /// sample was not made.
    fn of_read(read: KeyLengths, layout: Layout) -> Self {
        Self {
            keys: read.keys(),
            lengths: read,
            read,
            bound: false,
            agrees: true,
            anywhere: false,
            failed_below: 0,
            layout,
            form: Form::Hashed {
                sample: Sampled::Unknown,
            },
        }
    }

    /// The distinct keys: exact from the bitmap of integer keys, or while the sketch
    /// keeps them all; else a likelihood bound, four standard deviations above for keys
    /// chosen with no regard to the hash; or every key read ([`sure`](Self::sure)).
    #[must_use]
    pub fn keys(&self) -> u64 {
        self.keys
    }

    /// Whether what is planned from these figures rests on the keys' hashes: their
    /// count where it is a sketch's bound, and where the passes of the hashed form put
    /// them. Keys chosen against the hash can break it; [`sure`](Self::sure) gives what
    /// holds whatever the keys. A bitmap that is kept rests on no hash.
    #[must_use]
    pub fn likely(&self) -> bool {
        let hashed = match self.form {
            Form::Dense { largest, held, .. } => {
                !matches!(held, Held::Set(_)) || !dense_enough(self.keys, largest)
            }
            Form::Hashed { .. } => true,
        };
        hashed && !self.anywhere
    }

    /// These keys, of a hashed form, as keys that the bitmap of integer keys holds, the
    /// largest `largest`, which the budget refused while they were read: the form they
    /// take in a budget that holds it, their set holding `counted` when it was counted.
    fn in_bitmap(&self, largest: u32, counted: Option<SetBytes>) -> Self {
        let sample = match self.form {
            Form::Dense { sample, .. } | Form::Hashed { sample } => sample,
        };
        Self {
            form: Form::Dense {
                largest: Some(largest),
                held: counted.map_or(Held::AtMost, Held::Counted),
                sample,
            },
            ..*self
        }
    }

    /// The same keys counted by what holds whatever they are: every key read, as often
    /// as it was, where a sketch counted them, and wherever their hashes put them. A
    /// bitmap's keys are exact.
    #[must_use]
    pub fn sure(&self) -> Self {
        Self {
            keys: if self.bound {
                self.read.keys()
            } else {
                self.keys
            },
            lengths: if self.bound { self.read } else { self.lengths },
            bound: false,
            anywhere: true,
            ..*self
        }
    }

    /// The keys of a hashed form counted as `keys` keys of `lengths`, exact counts of
    /// every key that bound them too; a sketch's exact figures may be lower. A bitmap's
    /// keys are exact.
    pub(crate) fn with(&self, keys: u64, lengths: KeyLengths) -> Self {
        match self.form {
            Form::Dense { .. } => *self,
            Form::Hashed { .. } => Self {
                keys: if self.bound {
                    keys
                } else {
                    keys.min(self.keys)
                },
                lengths,
                bound: false,
                ..*self
            },
        }
    }

    /// What the dictionary holds once built, and what building it needs at the least:
    /// while the keys are read, and from there, the keys collected, no less than a room
    /// the passes failed in. Keys counted without their bitmap are counted at the most:
    /// where the dense rule keeps the bitmap for that many, it may not for the keys
    /// there are, and both forms are counted.
    pub(crate) fn needs(&self) -> (u64, Working) {
        let keys = self.keys;
        let hashed = |lengths: &KeyLengths, sample: Sampled| {
            (
                hashed_resident(keys, sample.bits()),
                hashed_least(lengths, sample, self.layout, self.anywhere),
            )
        };
        let (resident, working) = match self.form {
            Form::Dense {
                largest,
                held,
                sample,
            } => {
                let max = largest.unwrap_or(0);
                let counted = matches!(held, Held::Set(_));
                let held = match held {
                    Held::Set(held) | Held::Counted(held) => held,
                    Held::AtMost => SetBytes::at_most(DenseBits::bytes_at_most(keys, max)),
                };
                let kept = (
                    RankBitmap::bytes(DenseBits::words_through(max)),
                    bitmap_least(held, max),
                );
                let (resident, passes) = hashed(&KeyLengths::uniform(keys, 8), sample);
                let rehashed = (resident, passes.after(kept.1.collecting, held));
                match (dense_enough(keys, largest), counted) {
                    (true, true) => kept,
                    (true, false) => (
                        kept.0.max(rehashed.0),
                        Working {
                            building: kept.1.building.max(rehashed.1.building),
                            ..kept.1
                        },
                    ),
                    (false, _) => rehashed,
                }
            }
            Form::Hashed { sample } => hashed(&self.lengths, sample),
        };
        let building = working.building.max(self.failed_below);
        (
            resident,
            Working {
                building,
                ..working
            },
        )
    }
}

/// A record of phase C: a distinct key, where its slot is, and its first position.
struct Located<'r> {
    pos: u64,
    unit: u32,
    local: u32,
    key: &'r [u8],
}

/// The bytes before the key in a phase-C record: the position (unless the order is by
/// key), the unit, the local slot, and the key length for variable-width keys.
fn located_header(order: IdOrder, width: Option<usize>) -> usize {
    usize::from(order != IdOrder::SortedKey) * 8 + 8 + usize::from(width.is_none()) * 4
}

/// The keys at or above which the bitmap of integer keys ends, for an input of at most
/// `max_keys` distinct keys ([`BuildOptions::max_keys`]): such a key can only end in the
/// hashed form.
pub(crate) fn bitmap_limit(max_keys: Option<u64>) -> u64 {
    max_keys.map_or(u64::MAX, |keys| keys.saturating_mul(DENSE_BITS_PER_KEY))
}

/// The dense rule: a bitmap of `max + 1` bits for `n` keys is kept only when it takes
/// at most [`DENSE_BITS_PER_KEY`] bits per key.
pub(crate) fn dense_enough(n: u64, max: Option<u32>) -> bool {
    max.is_none_or(|m| u64::from(m) < DENSE_BITS_PER_KEY.saturating_mul(n))
}

impl<'a, Sc: Scratch> Distinct<'a, Sc> {
    /// The keys that were invalid rows.
    #[must_use]
    pub fn invalid(&self) -> &InvalidKeys {
        &self.invalid
    }

    /// What the read found of the distinct keys: their count and lengths, exact from
    /// the bitmap of integer keys, else from a sketch of the keys read, exact or a
    /// likelihood bound, and the form the dictionary takes.
    #[must_use]
    pub fn collected(&self) -> Collected {
        if let Some(dense) = &self.dense {
            let (keys, largest) = dense.count_and_max();
            let lengths = KeyLengths::uniform(keys, 8);
            // The sample of the hashed form the keys take where the dense rule does not
            // keep the bitmap.
            let sample = if dense_enough(keys, largest) {
                Sampled::Unknown
            } else {
                let keys = sampled(dense, dense_base(self.column), self.seed);
                Sampled::Keys {
                    keys,
                    bytes: 8 * keys,
                }
            };
            return Collected {
                keys,
                lengths,
                read: lengths,
                bound: false,
                agrees: true,
                anywhere: false,
                failed_below: 0,
                layout: self.layout,
                form: Form::Dense {
                    largest,
                    held: Held::Set(dense.held()),
                    sample,
                },
            };
        }
        let sketch = &self.sketch.0;
        let (keys, lengths) = sketch.distinct();
        let mut sampled = KeyLengths::default();
        for item in &self.sample.items {
            sampled.add(widen(item.3));
        }
        Collected {
            keys,
            lengths,
            read: sketch.read(),
            bound: !sketch.kept_all(),
            agrees: sketch.agrees(&sampled, 1 << SAMPLE_BITS),
            anywhere: false,
            failed_below: 0,
            layout: self.layout,
            form: Form::Hashed {
                sample: Sampled::Keys {
                    keys: sampled.keys(),
                    bytes: sampled.bytes(),
                },
            },
        }
    }

    /// Builds the dictionary.
    ///
    /// # Errors
    ///
    /// [`DictionaryError::TooManyNodes`] at 2^32 distinct keys;
    /// [`DictionaryError::HashCollision`] if two keys share their 128-bit hash,
    /// [`DictionaryError::Unsolvable`] if a part cannot be solved and
    /// [`DictionaryError::Uneven`] if a unit holds far more than its share (retry with
    /// another seed in each case); budget, read and scratch errors.
    pub fn build(mut self) -> Result<Dictionary<'a, Sc::Source>, DictionaryError> {
        self.sketch.0 = KeySketch::default();
        self.sketch.1.shrink_to(0);
        if self.dense.is_some() {
            self.build_dense()
        } else {
            self.build_hashed()
        }
    }

    fn build_hashed(mut self) -> Result<Dictionary<'a, Sc::Source>, DictionaryError> {
        let width = self.kind.width();
        let sampled = widen(self.sample.items.len());
        let estimate = sampled << SAMPLE_BITS;
        let part_bits = part_bits_for(estimate);
        let unit_bits = part_bits.min(FINE_BITS);
        let units = 1_usize << unit_bits;
        let fine_per_unit = FINE >> unit_bits;
        // On the stack: nothing is reserved yet.
        let mut unit_sampled = [0_u64; FINE];
        for (h, ..) in &self.sample.items {
            unit_sampled[top_bits(h.hi, unit_bits)] += 1 << SAMPLE_BITS;
        }
        // A unit's keys follow their hashes, and the budget is planned for each unit's
        // share four standard deviations above its mean: a sample that puts a unit four
        // standard deviations above its share of the sample (a binomial count), as
        // crafted keys can, is hashed again with the next seed, before anything is made
        // for the phases.
        let mean = sampled.div_ceil(widen(units));
        let share = (mean + 4 * ceil_sqrt(mean - mean / widen(units)) + 4) << SAMPLE_BITS;
        if unit_sampled[..units].iter().any(|&keys| keys > share) {
            return Err(DictionaryError::Uneven);
        }
        // Every phase splits its work into tasks of about this many bytes; the split
        // follows the budget and never changes the result.
        let task_bytes = task_bytes(self.accountant.available());
        let avg_key = sampled_key(sampled, widen(self.sample.arena.len()));

        // Phase C's buckets: ranges of the order value, cut at quantiles of the sample.
        let buckets = order_buckets(sampled, avg_key, task_bytes);
        // Each bucket's write buffer, and its entries in the vectors of the phases.
        let per_bucket = WRITE_BUFFER
            + size_of::<Spill<Sc::Writer>>()
            + size_of::<Sc::Source>()
            + size_of::<Splitter<'_>>()
            + 3 * 8;
        debug_assert!(per_bucket <= WRITE_BUFFER + BUCKET_SMALL);
        let _bucket_buffers = Reservation::new(
            self.accountant,
            "id dictionary write buffers",
            buckets * widen(per_bucket),
        )?;
        self.sample.sort(self.order);
        let splitters = self.sample.splitters(index(buckets));
        let bucket_count = splitters.len() + 1;

        // Phase B: per unit, dedupe across runs, solve the unit's parts, and send each
        // key to its phase-C bucket.
        let unit_tasks: Vec<usize> = (0..units).collect();
        let mut mphf = Mphf {
            part_bits,
            ..Mphf::default()
        };
        // The hash function stays in memory with the dictionary: each task reserves
        // its parts and hands the reservation over with them.
        let mut resident: Vec<Reservation<'a>> = Vec::with_capacity(units + 1);
        // The start of each part's slots (the parts themselves are reserved by the
        // tasks that solve them).
        resident.push(Reservation::new(
            self.accountant,
            "id dictionary hash function",
            (1_u64 << part_bits) * 4,
        )?);
        let mut unit_base: Vec<u32> = Vec::with_capacity(units + 1);
        let mut total = 0_u64;
        let mut bucket_spills = (0..bucket_count)
            .map(|_| Spill::new(self.scratch, "id dictionary order bucket"))
            .collect::<std::io::Result<Vec<_>>>()?;
        let mut bucket_counts = vec![0_u64; bucket_count];
        in_rounds(
            self.accountant,
            DISTINCT_KEYS,
            &unit_tasks,
            // A guess, the task reserves what it really needs as it goes: the unit's
            // share of the sampled keys, at the memory per key the task needs, and no
            // more than the budget has left, so that a lone task needs only what it uses.
            |&u| {
                (unit_sampled[u] * (100 + 2 * avg_key) + (1 << 16)).min(self.accountant.available())
            },
            |&u, grant| self.unit_task(u, fine_per_unit, part_bits, unit_bits, &splitters, grant),
            |_, out: UnitOut<'a>| {
                unit_base.push(u32::try_from(total).map_err(|_| super::too_many_nodes(total))?);
                total += u64::from(out.n);
                check_node_count(total)?;
                for p in out.parts {
                    mphf.push(p);
                }
                resident.push(out.resident);
                for (r, bytes) in out.buckets.iter().enumerate() {
                    bucket_spills[r].write(bytes)?;
                    bucket_counts[r] += out.counts[r];
                }
                Ok(())
            },
        )?;
        drop(self.runs);
        unit_base.push(u32::try_from(total).map_err(|_| super::too_many_nodes(total))?);
        let n = total;

        // Phase C: per bucket, sort by order value and assign ids; write the arrays that
        // are in id order, and send each (slot, …) to phase D's scatter.
        let slot_layout = self.layout == Layout::SlotOrdered;
        let payload_width = match (slot_layout, width) {
            (false, _) => Some(4),
            (true, Some(w)) => Some(w + 4),
            (true, None) => None,
        };
        let mut scatter = Scatter::new(
            self.scratch,
            self.accountant,
            n,
            payload_width,
            8 + avg_key,
            task_bytes / 3,
        )?;
        let mut out = SectionWriters::new(self.scratch, self.accountant, self.layout, width)?;
        let bucket_sources = bucket_spills
            .into_iter()
            .map(|s| s.seal(self.scratch))
            .collect::<std::io::Result<Vec<_>>>()?;
        let mut bucket_base = Vec::with_capacity(bucket_count);
        let mut acc = 0_u64;
        for c in &bucket_counts {
            bucket_base.push(acc);
            acc += c;
        }
        debug_assert_eq!(acc, n);
        let bucket_tasks: Vec<usize> = (0..bucket_count).collect();
        let order = self.order;
        let pages = self.accountant.pages();
        let (range_len, range_count) = (scatter.range_len(), scatter.range_count());
        // Exactly what a phase-C task holds: the bucket read, the records, and the
        // outputs (all allocated at their final size).
        let phase_c_bytes = |r: usize| -> u64 {
            let bytes = bucket_sources[r].len();
            let count = bucket_counts[r];
            let keys = bytes.saturating_sub(count * widen(located_header(order, width)));
            let located = count * widen(std::mem::size_of::<Located<'_>>());
            let outputs = if slot_layout {
                // id_to_slot, and records of slot + (length) + payload.
                count * 4 + count * (4 + 4 + if width.is_none() { 4 } else { 0 }) + keys
            } else {
                // keys, lengths, and records of slot + id.
                keys + if width.is_none() { count * 8 } else { 0 } + count * 8
            };
            // Plus the payload buffer (one key) and small vectors.
            bytes
                + located
                + outputs
                + widen(range_count) * (24 + 8)
                + widen(MAX_KEY_BYTES)
                + (1 << 12)
        };
        let mut key_offset = 0_u64;
        in_rounds(
            self.accountant,
            "id dictionary order bucket",
            &bucket_tasks,
            |&r| phase_c_bytes(r),
            |&r, grant| {
                let count = index(bucket_counts[r]);
                let bytes = read_all(&bucket_sources[r], pages)?;
                let mut items = parse_located(&bytes, order, width, count, pages)?;
                match order {
                    IdOrder::SortedKey => items.sort_unstable_by(|a, b| a.key.cmp(b.key)),
                    _ => items.sort_unstable_by(|a, b| (a.pos, a.key).cmp(&(b.pos, b.key))),
                }
                let slot_of = |it: &Located<'_>| unit_base[index(u64::from(it.unit))] + it.local;
                // Exact sizes of every output.
                let key_bytes: usize = items.iter().map(|it| it.key.len()).sum();
                let record_len = |it: &Located<'_>| {
                    4 + usize::from(payload_width.is_none()) * 4
                        + match (slot_layout, width) {
                            (false, _) => 4,
                            (true, Some(w)) => w + 4,
                            (true, None) => 4 + it.key.len(),
                        }
                };
                let mut range_sizes = vec![0_usize; range_count];
                for it in &items {
                    range_sizes[index(u64::from(slot_of(it)) / range_len)] += record_len(it);
                }
                let mut ranges = range_sizes
                    .iter()
                    .map(|&s| buf(pages, s))
                    .collect::<Result<Vec<Buf<u8>>, _>>()?;
                let mut keys = buf(pages, if slot_layout { 0 } else { key_bytes })?;
                let mut lens = buf(
                    pages,
                    if slot_layout || width.is_some() {
                        0
                    } else {
                        count
                    },
                )?;
                let mut id_to_slot = buf(pages, if slot_layout { 4 * count } else { 0 })?;
                let mut payload = Vec::with_capacity(4 + MAX_KEY_BYTES);
                for (i, it) in items.iter().enumerate() {
                    let id = u32::try_from(bucket_base[r] + widen(i)).expect("checked below 2^32");
                    let slot = slot_of(it);
                    payload.clear();
                    if slot_layout {
                        id_to_slot.extend_from_slice(&slot.to_le_bytes());
                        if width.is_some() {
                            payload.extend_from_slice(it.key);
                            payload.extend_from_slice(&id.to_le_bytes());
                        } else {
                            payload.extend_from_slice(&id.to_le_bytes());
                            payload.extend_from_slice(it.key);
                        }
                    } else {
                        keys.extend_from_slice(it.key);
                        if width.is_none() {
                            lens.push(widen(it.key.len()));
                        }
                        payload.extend_from_slice(&id.to_le_bytes());
                    }
                    let range = index(u64::from(slot) / range_len);
                    Scatter::<'_, Sc>::encode(payload_width, slot, &payload, &mut ranges[range]);
                }
                Ok(((keys, lens, id_to_slot, ranges), grant))
            },
            |_, (keys, lens, id_to_slot, ranges)| {
                if let Some(w) = out.keys.as_mut() {
                    w.write(&keys)?;
                }
                if let Some(offsets) = out.key_offsets.as_mut() {
                    for l in lens {
                        key_offset += l;
                        offsets.write(&key_offset.to_le_bytes())?;
                    }
                }
                if let Some(w) = out.id_to_slot.as_mut() {
                    w.write(&id_to_slot)?;
                }
                for (range, bytes) in ranges.iter().enumerate() {
                    scatter.append(range, bytes)?;
                }
                Ok(())
            },
        )?;
        drop(bucket_sources);

        // Phase D: arrays in slot order.
        let (slot_main, slot_offsets) = out.slot_ordered();
        scatter.finish(self.scratch, self.accountant, slot_main, slot_offsets)?;

        let header = Header {
            kind: self.kind,
            column: self.column,
            order: self.order,
            layout: self.layout,
            repr: Repr::Hashed,
            renumbered: false,
            n,
            hash_seed: self.seed,
            part_bits,
            parts: u32::try_from(mphf.parts.len()).expect("at most 2^16 parts"),
        };
        out.finish(
            self.scratch,
            header,
            Some(mphf),
            None,
            self.accountant,
            resident,
        )
    }

    fn bucket_of(splitters: &[Splitter<'_>], order: IdOrder, pos: u64, key: &[u8]) -> usize {
        match order {
            IdOrder::SortedKey => splitters.partition_point(|s| s.key <= key),
            _ => splitters.partition_point(|s| (s.pos, s.key) <= (pos, key)),
        }
    }

    fn unit_task(
        &self,
        unit: usize,
        fine_per_unit: usize,
        part_bits: u32,
        unit_bits: u32,
        splitters: &[Splitter<'_>],
        grant: Reservation<'a>,
    ) -> Result<(UnitOut<'a>, Reservation<'a>), DictionaryError> {
        let fixed = self.kind.width();
        let (a, b) = (unit * fine_per_unit, (unit + 1) * fine_per_unit);
        // Memory beyond the round's estimate is taken as the task goes; a refusal
        // defers the task to a smaller round (`in_rounds`).
        let mut credit = Credit::from_reservation(grant);
        let pages = self.accountant.pages();
        let mut table = KeyTable::new(pages);
        credit.require(widen(READ_WINDOW))?;
        let mut window = filled(pages, READ_WINDOW, 0_u8)?;
        for runs in &self.runs {
            runs.for_each_span(a, b, |start, len| {
                for_each_record(
                    &runs.source,
                    start,
                    len,
                    fixed,
                    &mut window,
                    |hash, pos, key| {
                        if table.insert(hash, pos, key, Some(&mut credit))? == Inserted::Full {
                            return Err(refused(self.accountant));
                        }
                        Ok(())
                    },
                )
            })?;
        }
        drop(window);
        credit.give(widen(READ_WINDOW));
        // Everything else the task holds, now that its keys are known: the hashes by
        // part, the solver's working memory for the largest part, the solved parts,
        // and the records for phase C — each allocated at its exact size.
        let parts_per_unit = 1_usize << (part_bits - unit_bits);
        let part_of = |h: KeyHash| top_bits(h.hi, part_bits) - (unit << (part_bits - unit_bits));
        let mut part_sizes = vec![0_u32; parts_per_unit];
        let mut bucket_sizes = vec![0_usize; splitters.len() + 1];
        let header = located_header(self.order, fixed);
        for e in table.entries() {
            part_sizes[part_of(e.hash)] += 1;
            let key = table.key(e);
            bucket_sizes[Self::bucket_of(splitters, self.order, e.pos, key)] += header + key.len();
        }
        let distinct = widen(table.len());
        let largest = part_sizes.iter().copied().max().unwrap_or(0);
        let parts_bytes: u64 = part_sizes.iter().map(|&p| Part::bytes_for(p)).sum();
        let hashes_bytes = distinct * 16 + widen(parts_per_unit) * 24;
        let outputs: u64 = bucket_sizes.iter().map(|&s| widen(s) + 24).sum::<u64>()
            + widen(bucket_sizes.len()) * 8
            + widen(parts_per_unit) * 12;
        credit.require(hashes_bytes + Part::solver_bytes(largest) + parts_bytes + outputs)?;
        let mut by_part = part_sizes
            .iter()
            .map(|&s| buf(pages, index(u64::from(s))))
            .collect::<Result<Vec<Buf<KeyHash>>, _>>()?;
        for e in table.entries() {
            by_part[part_of(e.hash)].push(e.hash);
        }
        let mut parts = Vec::with_capacity(parts_per_unit);
        let mut part_base = Vec::with_capacity(parts_per_unit);
        let mut n = 0_u32;
        for hashes in &by_part {
            let part = build_part(hashes, pages).map_err(|e| match e {
                PartError::Collision => DictionaryError::HashCollision,
                PartError::Unsolvable => DictionaryError::Unsolvable,
                PartError::NoMemory(e) => e.into(),
            })?;
            part_base.push(n);
            n += part.n;
            parts.push(part);
        }
        drop(by_part);
        let mut buckets = bucket_sizes
            .iter()
            .map(|&s| buf(pages, s))
            .collect::<Result<Vec<Buf<u8>>, _>>()?;
        let mut counts = vec![0_u64; splitters.len() + 1];
        let unit_u32 = u32::try_from(unit).expect("at most 2^10 units");
        for e in table.entries() {
            let p = part_of(e.hash);
            let local = part_base[p] + parts[p].eval(e.hash);
            let key = table.key(e);
            let r = Self::bucket_of(splitters, self.order, e.pos, key);
            let out = &mut buckets[r];
            if self.order != IdOrder::SortedKey {
                out.extend_from_slice(&e.pos.to_le_bytes());
            }
            out.extend_from_slice(&unit_u32.to_le_bytes());
            out.extend_from_slice(&local.to_le_bytes());
            if fixed.is_none() {
                out.extend_from_slice(&u32::try_from(key.len()).expect("short key").to_le_bytes());
            }
            out.extend_from_slice(key);
            counts[r] += 1;
        }
        // The parts stay in memory with the dictionary: their reservation goes with
        // them.
        let resident = credit.split_off(parts_bytes);
        Ok((
            UnitOut {
                parts,
                n,
                buckets,
                counts,
                resident,
            },
            credit.into_reservation(),
        ))
    }

    fn build_dense(mut self) -> Result<Dictionary<'a, Sc::Source>, DictionaryError> {
        let bits = self.dense.take().expect("dense path");
        // The rule first, from the containers in place: a sparse set is never copied
        // into a bitmap spanning its largest key.
        let (n, max) = bits.count_and_max();
        if !dense_enough(n, max) {
            return Self::rehash(
                self.column,
                self.kind,
                self.layout,
                self.seed,
                self.accountant,
                self.scratch,
                self.invalid,
                &bits,
            );
        }
        // The rank bitmap is a copy of the containers, made while they still exist.
        let copy = Reservation::new(self.accountant, BITMAP, RankBitmap::bytes(bits.word_len()))?;
        let bitmap = RankBitmap::new(bits.into_words())?;
        let header = Header {
            kind: self.kind,
            column: self.column,
            order: IdOrder::SortedKey,
            layout: self.layout,
            repr: Repr::Dense,
            renumbered: false,
            n: u64::from(bitmap.len()),
            hash_seed: self.seed,
            part_bits: 0,
            parts: 0,
        };
        let out = SectionWriters::new_dense();
        out.finish(
            self.scratch,
            header,
            None,
            Some(bitmap),
            self.accountant,
            vec![copy],
        )
    }

    /// Builds the hashed form of the keys of a bitmap.
    #[expect(
        clippy::too_many_arguments,
        reason = "the fields of a consumed Distinct"
    )]
    fn rehash(
        column: IdColumnType,
        kind: KeyKind,
        layout: Layout,
        seed: u64,
        accountant: &'a dyn MemoryAccountant,
        scratch: &'a Sc,
        invalid: InvalidKeys,
        bits: &Settled<'a>,
    ) -> Result<Dictionary<'a, Sc::Source>, DictionaryError> {
        let options = BuildOptions {
            order: IdOrder::SortedKey,
            layout,
            kind: Some(kind),
            dense: false,
            hash_seed: seed,
            max_keys: None,
        };
        let collector = Collector::new(column, kind, &options, accountant, scratch)?;
        let base = dense_base(column);
        let grain = NonZeroUsize::new(64).expect("non-zero");
        // The error of the first range that failed: one slot, however many ranges.
        let failed: Mutex<Option<(usize, DictionaryError)>> = Mutex::new(None);
        par::for_each_range(DenseBits::CONTAINERS, grain, |r| {
            let start = r.start;
            let added = collector.worker().and_then(|mut worker| {
                bits.for_each_key(r, |bit| {
                    let code = base + u64::from(bit);
                    worker.add_normalized(u64::from(bit), &code.to_be_bytes())
                })
            });
            if let Err(e) = added {
                let mut failed = lock(&failed);
                if failed.as_ref().is_none_or(|(first, _)| start < *first) {
                    *failed = Some((start, e));
                }
            }
        });
        let failed = failed.into_inner().unwrap_or_else(PoisonError::into_inner);
        failed.map_or(Ok(()), |(_, e)| Err(e))?;
        let mut distinct = collector.finish()?;
        distinct.invalid = invalid;
        distinct.build_hashed()
    }
}

/// How many keys of `bits`, normalized from `base`, the sample of their hashed form with
/// `seed` holds ([`SAMPLE_BITS`]).
fn sampled(bits: &Settled<'_>, base: u64, seed: u64) -> u64 {
    let grain = NonZeroUsize::new(64).expect("non-zero");
    let sampled = AtomicU64::new(0);
    par::for_each_range(DenseBits::CONTAINERS, grain, |r| {
        let mut keys = 0;
        let counted = bits.for_each_key(r, |bit| {
            let code = base + u64::from(bit);
            let hash = KeyHash::of(&code.to_be_bytes(), seed);
            keys += u64::from(hash.lo.trailing_zeros() >= SAMPLE_BITS);
            Ok(())
        });
        debug_assert!(counted.is_ok(), "counting does not fail");
        sampled.fetch_add(keys, Ordering::Relaxed);
    });
    sampled.into_inner()
}

fn refused(accountant: &dyn MemoryAccountant) -> DictionaryError {
    DictionaryError::Budget(InsufficientBudget::new(
        DISTINCT_KEYS,
        1 << 16,
        accountant.available(),
    ))
}

/// A boundary between two phase-C buckets: a key of the sample and its position.
struct Splitter<'s> {
    pos: u64,
    key: &'s [u8],
}

struct UnitOut<'a> {
    parts: Vec<Part>,
    n: u32,
    buckets: Vec<Buf<u8>>,
    counts: Vec<u64>,
    resident: Reservation<'a>,
}

fn parse_located(
    bytes: &[u8],
    order: IdOrder,
    width: Option<usize>,
    count: usize,
    pages: Pages,
) -> Result<Buf<Located<'_>>, DictionaryError> {
    let mut items = buf(pages, count)?;
    let mut at = 0;
    let truncated = || DictionaryError::Corrupt("truncated order bucket");
    while at < bytes.len() {
        let mut take = |n: usize| -> Result<&[u8], DictionaryError> {
            let f = bytes.get(at..at + n).ok_or_else(truncated)?;
            at += n;
            Ok(f)
        };
        let pos = if order == IdOrder::SortedKey {
            0
        } else {
            u64_at(take(8)?, 0)
        };
        let unit = u32_at(take(4)?, 0);
        let local = u32_at(take(4)?, 0);
        let len = match width {
            Some(w) => w,
            None => usize_of(u32_at(take(4)?, 0)),
        };
        let key = take(len)?;
        if items.len() == count {
            return Err(DictionaryError::Corrupt("order bucket longer than counted"));
        }
        items.push(Located {
            pos,
            unit,
            local,
            key,
        });
    }
    Ok(items)
}

/// Bytes a piece of [`for_each_record_chunk`] holds at most, but for one record.
pub(crate) const READ_PIECE: usize = 1 << 20;

/// Reads `source` in pieces of records of `record` bytes (as many as `most` bytes hold,
/// at least one) and calls `f` with each piece's first record index and bytes: from the
/// source's own memory when it holds its bytes there, else through a buffer of one
/// piece, reserved against `accountant` while it reads.
pub(crate) fn for_each_record_chunk(
    source: &dyn ByteSource,
    record: usize,
    most: usize,
    accountant: &dyn MemoryAccountant,
    mut f: impl FnMut(u64, &[u8]) -> Result<(), DictionaryError>,
) -> Result<(), DictionaryError> {
    let record = record.max(1);
    let total = source.len() / widen(record);
    let per_read = index(total.min(widen((most / record).max(1))));
    let held = source.as_slice();
    let buffer = if held.is_some() { 0 } else { per_read * record };
    let _buffer = Reservation::new(accountant, "id dictionary read buffer", widen(buffer))?;
    let mut buf = filled(accountant.pages(), buffer, 0_u8)?;
    let mut i = 0_u64;
    while i < total {
        let count = index((total - i).min(widen(per_read)));
        let (at, len) = (i * widen(record), count * record);
        let bytes = match held {
            Some(all) => &all[index(at)..index(at) + len],
            None => {
                source.read_at(at, &mut buf[..len])?;
                &buf[..len]
            }
        };
        f(i, bytes)?;
        i += widen(count);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    impl Passes<'_> {
        /// The most the passes hold when they start with `room` bytes free: the build takes
        /// its tasks from what the sample leaves of it.
        fn needs(&self, room: u64) -> u64 {
            self.held(self.split(task_bytes(room.saturating_sub(self.sample_bytes()))))
        }
    }

    /// A few groups of keys of one length each: 1 to 3,000,000 keys of 1 to 65,536
    /// bytes.
    fn groups() -> impl Strategy<Value = Vec<(u64, u64)>> {
        let keys = prop_oneof![1_u64..300, 300_u64..100_000, 100_000_u64..3_000_000];
        let len = prop_oneof![1_u64..16, 16_u64..1_000, 1_000_u64..=65_536];
        proptest::collection::vec((keys, len), 1..5)
    }

    fn grouped(groups: &[(u64, u64)]) -> KeyLengths {
        let mut lengths = KeyLengths::default();
        for &(keys, len) in groups {
            lengths.merge(&KeyLengths::uniform(keys, len));
        }
        lengths
    }

    /// The lengths of a few groups of keys of one length each ([`groups`]).
    fn lengths() -> impl Strategy<Value = KeyLengths> {
        groups().prop_map(|groups| grouped(&groups))
    }

    /// A sample of up to 4,000 keys of up to 3,000 bytes each: one the keys' hashes may
    /// give, or not.
    fn sample() -> impl Strategy<Value = Sampled> {
        (0_u64..4_000, 1_u64..3_000).prop_map(|(keys, key)| Sampled::Keys {
            keys,
            bytes: keys * key,
        })
    }

    fn sampled() -> impl Strategy<Value = Sampled> {
        prop_oneof![
            Just(Sampled::Unknown),
            (0_u32..=16).prop_map(Sampled::Parts),
            sample()
        ]
    }

    fn layouts() -> impl Strategy<Value = Layout> {
        prop_oneof![Just(Layout::Split), Just(Layout::SlotOrdered)]
    }

    /// A source of no keys that records what it is told of them.
    struct Told(Mutex<Vec<Collected>>);

    impl KeySource for Told {
        fn column(&self) -> IdColumnType {
            IdColumnType::Utf8
        }

        fn chunks(&self) -> usize {
            0
        }

        fn collected(&self, keys: &Collected) -> Result<(), DictionaryError> {
            lock(&self.0).push(*keys);
            Ok(())
        }

        fn read_chunk(
            &self,
            _: usize,
            _: &mut dyn FnMut(u64, Key<'_>) -> Result<(), DictionaryError>,
        ) -> Result<(), DictionaryError> {
            Ok(())
        }
    }

    /// A build that fails on its budget is told to need more than the room it failed
    /// in, what it held of it and what it was refused, also where the figures that hold
    /// whatever the keys fit that room: 10 keys, refused 5,000 bytes of which 1,000
    /// were free, in a room of 1 GiB.
    #[test]
    fn a_build_that_failed_needs_more_than_the_room_it_failed_in() {
        let room = 1 << 30;
        let budget = everygraph_core::Budget::new(room);
        let told = Collected::of_read(KeyLengths::uniform(10, 8), Layout::Split);
        assert!(told.sure().needs().1.building < room);
        let source = Told(Mutex::new(Vec::new()));
        let refused = InsufficientBudget::new("a pass", 5_000, 1_000);
        let failed = replanned(&source, Some(&told), refused.into(), &budget);
        assert!(matches!(failed, DictionaryError::Budget(e) if e.purpose == "a pass"));
        let again = lock(&source.0);
        assert_eq!(again.len(), 1);
        assert!(!again[0].likely());
        assert_eq!(again[0].needs().1.building, room + 4_000);
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(256))]

        /// The passes fit in every room from their least, and not a byte below it: the
        /// least itself, rooms any distance above it, and the rooms where the tasks grow
        /// enough for phase C to take one bucket fewer, on both sides: the passes may fit
        /// a room and not a larger one.
        #[test]
        fn the_passes_fit_in_every_room_from_their_least(
            lengths in lengths(),
            sample in sampled(),
            layout in layouts(),
            anywhere in any::<bool>(),
            above in proptest::collection::vec((0_u32..37, any::<u64>()), 24),
        ) {
            let passes = Passes::new(&lengths, sample, layout, anywhere);
            let least = passes.least();
            let held = passes.sample_bytes();
            let records = (passes.sampled.0 << SAMPLE_BITS) * (20 + passes.key.0) * 3;
            let steps = (1..48).map(|buckets| held + 8 * records.div_ceil(buckets));
            let rooms = above
                .iter()
                .map(|&(bits, more)| least + (more & ((1 << bits) - 1)))
                .chain(steps.flat_map(|room| [room.saturating_sub(1), room, room + 8]))
                .chain([least, u64::MAX]);
            for room in rooms.filter(|&room| room >= least) {
                let needs = passes.needs(room);
                prop_assert!(needs <= room, "least {}: {} in {}", least, needs, room);
            }
            // The least is the top of the last range of rooms that do not fit.
            let below = least.saturating_sub(1);
            prop_assert!(least == 0 || passes.needs(below) > below, "least {}", least);
        }

        /// More keys, and longer ones, never need less, the sample given: in every room,
        /// and at the least. A plan from bounds of the keys is then no lower than the
        /// plan from the keys themselves. Some keys of each group are made longer, by a
        /// byte to 65,535, and more keys are added.
        #[test]
        fn more_keys_need_no_less_with_the_same_sample(
            groups in groups(),
            more in lengths(),
            sample in sample(),
            layout in layouts(),
            anywhere in any::<bool>(),
            rooms in proptest::collection::vec((20_u32..37, any::<u64>()), 16),
            longer in proptest::collection::vec(
                (any::<u64>(), prop_oneof![1_u64..16, 16_u64..1_000, 1_000_u64..65_536]),
                4,
            ),
        ) {
            let mut larger = KeyLengths::default();
            for (&(keys, len), &(some, by)) in groups.iter().zip(&longer) {
                let made = some % (keys + 1);
                larger.merge(&KeyLengths::uniform(keys - made, len));
                larger.merge(&KeyLengths::uniform(made, (len + by).min(1 << 16)));
            }
            for &(keys, len) in groups.iter().skip(longer.len()) {
                larger.merge(&KeyLengths::uniform(keys, len));
            }
            larger.merge(&more);
            needs_no_less(&grouped(&groups), &larger, sample, layout, anywhere, &rooms)?;
        }
    }

    /// `many`, the keys of `few` with more keys or longer ones, needs no less in any of
    /// `rooms` (each its bits and a value), nor at its least.
    fn needs_no_less(
        few: &KeyLengths,
        many: &KeyLengths,
        sample: Sampled,
        layout: Layout,
        anywhere: bool,
        rooms: &[(u32, u64)],
    ) -> Result<(), TestCaseError> {
        let (few, many) = (
            Passes::new(few, sample, layout, anywhere),
            Passes::new(many, sample, layout, anywhere),
        );
        prop_assert!(
            few.least() <= many.least(),
            "{} {}",
            few.least(),
            many.least()
        );
        for &(bits, room) in rooms {
            let room = room & ((1 << bits) - 1);
            prop_assert!(few.needs(room) <= many.needs(room), "in {}", room);
        }
        Ok(())
    }

    /// A key made longer by a byte moves to the next bin of lengths, and the bin it
    /// leaves holds shorter keys: the passes still need no less.
    #[test]
    fn a_key_made_longer_by_a_byte_needs_no_less() {
        let lengths = |last| grouped(&[(100_000, 32_768), (1, last)]);
        let sample = Sampled::Keys {
            keys: 98,
            bytes: 98 * 32_768,
        };
        let rooms: Vec<_> = (20..37).map(|bits| (bits, u64::MAX)).collect();
        for layout in [Layout::Split, Layout::SlotOrdered] {
            for anywhere in [false, true] {
                needs_no_less(
                    &lengths(65_535),
                    &lengths(65_536),
                    sample,
                    layout,
                    anywhere,
                    &rooms,
                )
                .unwrap();
            }
        }
    }
}
