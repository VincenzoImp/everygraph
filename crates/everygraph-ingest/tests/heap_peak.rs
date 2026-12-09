// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The heap of the crate against what it reserves, as the counting allocator sees it.
//! Every reservation of a build covers the heap it is for: a sizing rule
//! that says fewer bytes than its buffers hold shows as heap beyond the ledger. The
//! heap a dictionary build uses stays within the budget its accountant was given
//! (spilled bytes go to files, so they are not on the heap). And the heap of the text
//! reader on zstd frames that declare a large window.
//!
//! This measures the heap as the program asks for it; the allocator's own retention on
//! top of it is in the reserve (`docs/ux-contract.md` P-21). The cases here are small
//! enough for CI; the large sizes run with `cargo test --release -p everygraph-ingest
//! --test heap_peak -- --ignored`.

#![cfg(unix)]
#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros,
    reason = "test code: files, processes and the environment"
)]

mod support;

use std::collections::BTreeMap;
use std::num::NonZeroUsize;
use std::sync::{Mutex, MutexGuard, PoisonError};

use everygraph_core::widen;
use everygraph_core::{Budget, ByteSource};
use everygraph_ingest::ids::{
    BuildOptions, Dictionary, DictionaryError, IdColumnType, IdOrder, Key, KeySource, Layout,
    MAX_KEY_BYTES, build_dictionary,
};
use support::dictionary::{
    Files, Sealed, Synthetic, binary20, hex, short, sparse_int, splitmix, url,
};

// The no-OOM suite's counting allocator and ledger, shared: a global allocator needs
// `unsafe` (CONTRIBUTING.md, "`unsafe`"), checked under Miri in `everygraph-memtest`.
#[path = "../../everygraph-memtest/src/counting.rs"]
#[allow(
    dead_code,
    reason = "the no-OOM suite uses all of it, this binary a part"
)]
mod counting;
#[path = "../../everygraph-memtest/src/ledger.rs"]
#[allow(
    dead_code,
    reason = "the no-OOM suite uses all of it, this binary a part"
)]
mod ledger;

use counting::peak_of;

#[global_allocator]
static HEAP: counting::Counting = counting::Counting;

/// Held over each whole test: under `cargo test` the tests of this binary run in one
/// process, and a thread another test starts, or the global pool its unscoped work
/// starts, while a scope is open counts in that scope.
static MEASURING: Mutex<()> = Mutex::new(());

/// [`MEASURING`], also after a test that failed while it held it.
fn alone() -> MutexGuard<'static, ()> {
    MEASURING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Runs `test` in a scope of the counting allocator, where only its threads count, on a
/// pool of as many threads as rayon's global pool has by default.
fn scope<R: Send>(test: impl FnOnce() -> R + Send) -> R {
    let threads = std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);
    counting::scope(threads, test)
}

struct Case {
    name: &'static str,
    column: IdColumnType,
    make: fn(u64, &mut Vec<u8>) -> Option<u64>,
    n: u64,
    budget: u64,
    order: IdOrder,
    layout: Layout,
}

/// Builds `case` and returns (heap peak above the start, ledger peak).
fn measure(case: &Case) -> (u64, u64) {
    let scratch = Files::new(
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "everygraph-heap-{}-{}",
            std::process::id(),
            case.name
        )),
    );
    let ledger = Budget::new(case.budget);
    let source = Synthetic {
        column: case.column,
        n: case.n,
        stream: case.n + case.n / 2,
        make: case.make,
    };
    let options = BuildOptions::default()
        .with_order(case.order)
        .with_layout(case.layout);
    let start = counting::start();
    let built = build_dictionary(&source, &options, &ledger, &scratch).unwrap();
    let heap = counting::peak() - start;
    assert!(!built.dictionary.is_empty());
    drop(built);
    drop(scratch);
    (u64::try_from(heap).unwrap(), ledger.peak())
}

fn check(cases: &[Case]) {
    for case in cases {
        let (heap, ledger) = measure(case);
        #[expect(clippy::print_stderr, reason = "the ratios are the test's report")]
        {
            eprintln!(
                "{}: heap peak {heap} B, ledger peak {ledger} B, budget {} B: heap/budget {:.3}, heap/ledger {:.3}",
                case.name,
                case.budget,
                heap as f64 / case.budget as f64,
                heap as f64 / ledger.max(1) as f64
            );
        }
        assert!(
            heap <= case.budget,
            "{}: heap {heap} above the budget {}",
            case.name,
            case.budget
        );
    }
}

fn cases(scale: u64) -> Vec<Case> {
    let utf8 = IdColumnType::Utf8;
    vec![
        Case {
            name: "short-sorted-split",
            column: utf8,
            make: short,
            n: 600_000 * scale,
            budget: (16 << 20) * scale,
            order: IdOrder::SortedKey,
            layout: Layout::Split,
        },
        Case {
            name: "short-sorted-slot",
            column: utf8,
            make: short,
            n: 600_000 * scale,
            budget: (16 << 20) * scale,
            order: IdOrder::SortedKey,
            layout: Layout::SlotOrdered,
        },
        Case {
            name: "short-first",
            column: utf8,
            make: short,
            n: 600_000 * scale,
            budget: (16 << 20) * scale,
            order: IdOrder::FirstAppearance,
            layout: Layout::Split,
        },
        Case {
            name: "hex",
            column: utf8,
            make: hex,
            n: 400_000 * scale,
            budget: (16 << 20) * scale,
            order: IdOrder::Natural,
            layout: Layout::Split,
        },
        Case {
            name: "url",
            column: utf8,
            make: url,
            n: 300_000 * scale,
            budget: (16 << 20) * scale,
            order: IdOrder::Natural,
            layout: Layout::SlotOrdered,
        },
        Case {
            name: "binary20",
            column: IdColumnType::FixedBinary { width: 20 },
            make: binary20,
            n: 500_000 * scale,
            budget: (16 << 20) * scale,
            order: IdOrder::Natural,
            layout: Layout::Split,
        },
        Case {
            name: "sparse-int",
            column: IdColumnType::UInt { bits: 64 },
            make: sparse_int,
            n: 500_000 * scale,
            budget: (16 << 20) * scale,
            order: IdOrder::Natural,
            layout: Layout::Split,
        },
    ]
}

#[test]
fn the_heap_stays_within_the_budget() {
    let _alone = alone();
    scope(|| {
        if cfg!(miri) {
            // Miri checks the allocator's `unsafe`, on a few hundred keys.
            let mut tiny = cases(1);
            tiny.truncate(2);
            for c in &mut tiny {
                c.n = 300;
            }
            check(&tiny);
        } else {
            check(&cases(1));
        }
    });
}

/// Large sizes: 15.5 M short keys under 256 MiB, and the others scaled alike.
#[test]
#[ignore = "minutes in a release build: cargo test --release -p everygraph-ingest --test heap_peak -- --ignored"]
fn the_heap_stays_within_the_budget_at_large_sizes() {
    let _alone = alone();
    scope(|| {
        check(&cases(16));
    });
}

/// Keys of 1 to 65,537 bytes, slices of one random text made before the measurement,
/// so that the source allocates nothing: the longest is one byte above
/// [`MAX_KEY_BYTES`], an invalid row.
struct Long {
    text: Vec<u8>,
    n: u64,
}

impl Long {
    fn new(n: u64) -> Self {
        let text = (0..2 * widen(MAX_KEY_BYTES + 1))
            .map(|i| splitmix(i).to_le_bytes()[0])
            .collect();
        Self { text, n }
    }
}

impl KeySource for Long {
    fn column(&self) -> IdColumnType {
        IdColumnType::Binary
    }
    fn chunks(&self) -> usize {
        usize::try_from(self.n.div_ceil(64)).unwrap()
    }
    fn read_chunk(
        &self,
        chunk: usize,
        f: &mut dyn FnMut(u64, Key<'_>) -> Result<(), DictionaryError>,
    ) -> Result<(), DictionaryError> {
        let start = widen(chunk) * 64;
        let longest = widen(MAX_KEY_BYTES + 1);
        for j in start..(start + 64).min(self.n + self.n / 2) {
            let i = splitmix(j) % self.n;
            let at = usize::try_from(splitmix(2 * i) % longest).unwrap();
            let len = usize::try_from(1 + splitmix(2 * i + 1) % longest).unwrap();
            f(j, Key::Bytes(&self.text[at..at + len]))?;
        }
        Ok(())
    }
}

/// Builds the dictionary of `source` under a counting ledger of `budget` bytes (the kind
/// detected), searches it by prefix, looks every key of the input up and checks it as
/// `verify --deep` does; then renumbers it, each id to the one after it, and checks the
/// result: returns the heap held beyond the ledger, by phase.
fn untracked_in_dictionary(
    source: &dyn KeySource,
    layout: Layout,
    budget: u64,
) -> Vec<(&'static str, u64)> {
    let scratch = Files::new(
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("heap-{}-dictionary", std::process::id())),
    );
    let ledger = ledger::Ledger::new(Some(budget), everygraph_core::Pages::HEAP, None);
    let options = BuildOptions::default().with_layout(layout);
    counting::start();
    let built = build_dictionary(source, &options, &ledger, &scratch).unwrap();
    let dict = built.dictionary;
    assert!(!dict.is_empty());
    match dict.prefix_search(&[1], 4) {
        Ok(_) | Err(DictionaryError::Unsupported(_)) => {}
        Err(e) => panic!("{e}"),
    }
    for chunk in 0..source.chunks() {
        source
            .read_chunk(chunk, &mut |_, key| {
                dict.lookup(key)?;
                Ok(())
            })
            .unwrap();
    }
    dict.verify().unwrap();
    let mut phases = counting::untracked_by_phase();
    // The permutation is the caller's: it is made before the heap is measured again.
    let n = dict.len();
    let permutation: Vec<u32> = (0..n).map(|id| (id + 1) % n).collect();
    counting::start();
    let renumbered = dict.renumber(&permutation, &scratch, &ledger).unwrap();
    renumbered.verify().unwrap();
    phases.extend(counting::untracked_by_phase());
    drop((renumbered, dict));
    assert_eq!(ledger.budget().used(), 0);
    phases
}

/// Every reservation of a dictionary build covers its heap: the heap held beyond the
/// ledger stays within a few KiB at every allocation, in every phase, on short keys
/// (more than 2^20 of them, spilled), on keys up to one byte above the longest allowed
/// and on fixed-width keys; on integers the bitmap holds, as bitmaps (from 0, kept),
/// as tables (1,000 apart) and as one table and one group a key (2^25 apart), both
/// hashed from it; and so do the prefix index, the look-ups, the check of every key and
/// the renumbering that follow.
#[test]
fn every_reservation_of_a_dictionary_covers_its_heap() {
    let _alone = alone();
    /// The small vectors of the control flow: the runs and workers listed, the invalid
    /// keys kept as examples.
    const UNRESERVED: u64 = 32 << 10;
    /// The set of integers holds no vector of the control flow, and frees each block
    /// before it gives its bytes back: less than a group of it (8 KiB).
    const SET: (&str, u64) = ("id dictionary dense bitmap", 4 << 10);

    if cfg!(miri) {
        return;
    }
    let source = |column, n: u64, make| -> Box<dyn KeySource> {
        Box::new(Synthetic {
            column,
            n,
            stream: n + n / 2,
            make,
        })
    };
    let (utf8, split, slot) = (IdColumnType::Utf8, Layout::Split, Layout::SlotOrdered);
    let integers = |n, make| source(IdColumnType::UInt { bits: 64 }, n, make);
    let cases = [
        (
            "short",
            source(utf8, (1 << 20) + (1 << 16), short),
            split,
            48 << 20,
        ),
        ("long", Box::new(Long::new(600)), slot, 64 << 20),
        ("url", source(utf8, 200_000, url), slot, 48 << 20),
        ("hex", source(utf8, 200_000, hex), split, 16 << 20),
        (
            "sparse-int",
            source(IdColumnType::UInt { bits: 64 }, 200_000, sparse_int),
            split,
            16 << 20,
        ),
        (
            "binary20",
            source(IdColumnType::FixedBinary { width: 20 }, 200_000, binary20),
            slot,
            16 << 20,
        ),
        (
            "dense-int",
            integers(200_000, |i, _| Some(i)),
            split,
            16 << 20,
        ),
        (
            "spread-int",
            integers(200_000, |i, _| Some(i * 1_000)),
            split,
            16 << 20,
        ),
        (
            "lone-int",
            integers(120, |i, _| Some(i << 25)),
            split,
            16 << 20,
        ),
    ];
    let mut failures = Vec::new();
    for (name, source, layout, budget) in cases {
        let phases = counting::scope(NonZeroUsize::new(4).unwrap(), || {
            untracked_in_dictionary(source.as_ref(), layout, budget)
        });
        #[expect(clippy::print_stderr, reason = "the bytes are the test's report")]
        {
            eprintln!("{name}: beyond the ledger by phase {phases:?}");
        }
        failures.extend(
            phases
                .iter()
                .filter(|p| p.1 > if p.0 == SET.0 { SET.1 } else { UNRESERVED })
                .map(|p| format!("{name}: {} B beyond the ledger in {:?}", p.1, p.0)),
        );
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Opening a dictionary holds its part table inside its ledger: a dictionary of 2^16
/// parts, the most a header allows, is opened with at most 8 KiB beyond the ledger,
/// while its table of 2 MiB is read. Its sections are those of a built dictionary of one
/// part, followed by 65,535 empty parts.
#[test]
fn opening_a_dictionary_holds_its_part_table_inside_its_ledger() {
    let _alone = alone();
    use everygraph_core::{Memory, MemorySource, Pages};

    if cfg!(miri) {
        return;
    }
    let scratch = Files::new(
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("heap-{}-parts", std::process::id())),
    );
    let source = Synthetic {
        column: IdColumnType::Utf8,
        n: 3_000,
        stream: 3_000,
        make: short,
    };
    let ledger = Budget::new(64 << 20);
    let built = build_dictionary(&source, &BuildOptions::default(), &ledger, &scratch).unwrap();
    let mut sections: BTreeMap<&str, Vec<u8>> = built
        .dictionary
        .sections()
        .map(|(name, s)| {
            let mut bytes = vec![0; usize::try_from(s.len()).unwrap()];
            s.read_at(0, &mut bytes).unwrap();
            (name, bytes)
        })
        .collect();
    drop(built);
    let u32_at = |b: &[u8], i: usize| u32::from_le_bytes(b[4 * i..4 * i + 4].try_into().unwrap());
    let (header, parts) = (&sections["ids.header"], &sections["ids.parts"]);
    assert_eq!((u32_at(header, 10), u32_at(header, 11)), (0, 1));
    // slot_base, n, slots, bucket_base, buckets, remap_base, seed, 0.
    let (n, slots, buckets) = (u32_at(parts, 1), u32_at(parts, 2), u32_at(parts, 4));
    let empty: Vec<u8> = [n, 0, 0, buckets, 0, slots - n, 0, 0]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    let mut table = parts.clone();
    for _ in 1..1 << 16 {
        table.extend_from_slice(&empty);
    }
    sections.insert("ids.parts", table);
    let header = sections.get_mut("ids.header").unwrap();
    header[40..44].copy_from_slice(&16_u32.to_le_bytes());
    header[44..48].copy_from_slice(&(1_u32 << 16).to_le_bytes());
    scope(|| {
        let ledger = std::sync::Arc::new(ledger::Ledger::new(None, Pages::HEAP, None));
        let memory = Memory::from(ledger.clone());
        counting::start();
        let opened = Dictionary::open(memory.accountant(), |name| {
            sections.get(name).map(|b| MemorySource::new(b.as_slice()))
        });
        let phases = counting::untracked_by_phase();
        assert_eq!(opened.unwrap().len(), n);
        assert!(
            phases.iter().all(|p| p.1 <= 8 << 10),
            "beyond the ledger {phases:?}"
        );
    });
}

/// The distinct-key pass holds nothing in memory for a run it spilled: a run's index is
/// in the scratch with its records. One worker reads the same keys in a budget that
/// spills a few runs and in one that spills many, and holds the same heap beyond the
/// ledger in both.
#[test]
fn the_distinct_key_pass_holds_the_same_heap_however_many_runs_it_spills() {
    let _alone = alone();
    use everygraph_ingest::hooks::spilled_runs;
    use everygraph_ingest::ids::{Collector, KeyKind};

    if cfg!(miri) {
        return;
    }
    let source = Synthetic {
        column: IdColumnType::Utf8,
        n: 1 << 18,
        stream: 3 << 17,
        make: short,
    };
    let pass = |budget: u64| {
        let scratch = Files::new(
            std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
                .join(format!("heap-{}-runs", std::process::id())),
        );
        let ledger = ledger::Ledger::new(Some(budget), everygraph_core::Pages::HEAP, None);
        let (column, options) = (source.column, BuildOptions::default());
        counting::start();
        let collector =
            Collector::new(column, KeyKind::Bytes, &options, &ledger, &scratch).unwrap();
        for chunk in 0..source.chunks() {
            let mut worker = collector.worker().unwrap();
            let mut add = |position, key: Key<'_>| worker.add(position, key).map(|_| ());
            source.read_chunk(chunk, &mut add).unwrap();
        }
        let distinct = collector.finish().unwrap();
        (
            spilled_runs(&distinct).unwrap(),
            counting::untracked_by_phase(),
        )
    };
    // A first pass makes what the thread allocates once.
    let ((few, held_few), (many, held_many)) = counting::scope(NonZeroUsize::MIN, || {
        pass(2 << 20);
        (pass(2 << 20), pass(500 << 10))
    });
    assert!(few < 32 && many > 6 * few, "{few} and {many} runs");
    assert_eq!(held_many, held_few, "{few} and {many} runs");
}

/// `Dictionary::verify` reserves a buffer of the longest key for each thread before it
/// reads a key: in a budget that holds one buffer and not four, a check on four threads
/// is refused before any buffer is allocated.
#[test]
fn a_check_of_a_dictionary_reserves_its_buffers_before_it_reads_a_key() {
    let _alone = alone();
    use everygraph_core::{MemoryAccountant, MemoryKind};

    if cfg!(miri) {
        return;
    }
    let scratch = Files::new(
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("heap-{}-check", std::process::id())),
    );
    // Four ranges of ids at least, keys of up to 64 KiB.
    let source = Synthetic {
        column: IdColumnType::Utf8,
        n: 100_000,
        stream: 100_000,
        make: short,
    };
    let ledger = ledger::Ledger::new(Some(64 << 20), everygraph_core::Pages::HEAP, None);
    let built = build_dictionary(&source, &BuildOptions::default(), &ledger, &scratch).unwrap();
    let room = widen(MAX_KEY_BYTES) * 3 / 2;
    ledger
        .try_reserve(
            "all but one buffer",
            MemoryKind::Anonymous,
            ledger.available() - room,
        )
        .unwrap();
    let (checked, held) = counting::scope(NonZeroUsize::new(4).unwrap(), || {
        peak_of(|| built.dictionary.verify())
    });
    assert!(
        matches!(checked, Err(DictionaryError::Budget(_))),
        "{checked:?}"
    );
    assert!(held < 4 << 10, "the check took {held} bytes");
}

/// `Dictionary::verify` holds no heap beyond its ledger that grows with its ids: a check
/// of 2^22 ids, 256 ranges of 2^14, holds what one of 2^16 holds, within 1 KiB. It fails
/// when the check keeps 5 bytes or more for each range: over 1 KiB for 252 ranges more.
#[test]
fn a_check_of_a_dictionary_holds_no_heap_per_range() {
    let _alone = alone();
    if cfg!(miri) {
        return;
    }
    let scratch = Files::new(
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("heap-{}-ranges", std::process::id())),
    );
    let ledger = ledger::Ledger::new(Some(1 << 30), everygraph_core::Pages::HEAP, None);
    let untracked = |n: u64| {
        let source = Synthetic {
            column: IdColumnType::Utf8,
            n,
            stream: n,
            make: short,
        };
        let built = build_dictionary(&source, &BuildOptions::default(), &ledger, &scratch).unwrap();
        scope(|| {
            counting::start();
            built.dictionary.verify().unwrap();
            counting::untracked_by_phase()
                .iter()
                .map(|p| p.1)
                .max()
                .unwrap_or(0)
        })
    };
    let (few, many) = (untracked(1 << 16), untracked(1 << 22));
    assert!(
        many <= few + (1 << 10),
        "{few} B for 2^16 ids, {many} B for 2^22"
    );
}

/// Opens the sections of `built` again with a fresh ledger, then builds the prefix
/// index alone: returns (the heap it allocated at its peak, what it reserved at its
/// peak). The keys are read from the scratch files, not from the heap.
fn prefix_index_peaks(built: &Dictionary<'_, Sealed>, prefix: &[u8], budget: u64) -> (u64, u64) {
    let sections: BTreeMap<&str, &Sealed> = built.sections().collect();
    let ledger = Budget::new(budget);
    let dict = Dictionary::open(&ledger, |name| sections.get(name).copied()).unwrap();
    let opened = ledger.used();
    let table = sections.get("ids.parts").map_or(0, ByteSource::len);
    assert_eq!(
        ledger.peak(),
        opened + table,
        "opening reserves what it keeps and, while it reads it, its part table"
    );
    let start = counting::start();
    let found = dict.prefix_search(prefix, 100).unwrap();
    let heap = counting::peak() - start;
    assert!(!found.is_empty());
    for id in found {
        let mut key = Vec::new();
        dict.normalized_key(id, &mut key).unwrap();
        assert!(key.starts_with(prefix), "{key:?}");
    }
    (u64::try_from(heap).unwrap(), ledger.peak() - opened)
}

/// The prefix index reserves every byte it allocates before it allocates it, and not
/// much more: its keys and their spans while it sorts them, then what it keeps, each at
/// its exact size.
#[test]
fn the_prefix_index_reserves_what_it_holds() {
    let _alone = alone();
    scope(|| {
        let n = if cfg!(miri) { 300 } else { 300_000 };
        type Make = fn(u64, &mut Vec<u8>) -> Option<u64>;
        let kinds: [(&str, IdColumnType, Make, &[u8]); 3] = [
            ("short", IdColumnType::Utf8, short, b"u12"),
            (
                "url",
                IdColumnType::Utf8,
                url,
                b"https://www.example-social-network.com/profiles/user-12",
            ),
            (
                "binary20",
                IdColumnType::FixedBinary { width: 20 },
                binary20,
                b"",
            ),
        ];
        for (name, column, make, prefix) in kinds {
            let scratch = Files::new(
                std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
                    .join(format!("heap-{}-prefix-{name}", std::process::id())),
            );
            let source = Synthetic {
                column,
                n,
                stream: n + n / 2,
                make,
            };
            let ledger = Budget::new(1 << 30);
            let built =
                build_dictionary(&source, &BuildOptions::default(), &ledger, &scratch).unwrap();
            let (heap, reserved) = prefix_index_peaks(&built.dictionary, prefix, 1 << 30);
            #[expect(clippy::print_stderr, reason = "the ratio is the test's report")]
            {
                eprintln!(
                    "{name}: prefix index heap peak {heap} B, reserved {reserved} B ({:.3})",
                    reserved as f64 / heap as f64
                );
            }
            // Unreserved: the result list, a few hundred bytes here.
            assert!(
                heap <= reserved + (4 << 10),
                "{name}: heap {heap} above its reservation {reserved}"
            );
            assert!(
                reserved <= heap + heap / 4,
                "{name}: reserved {reserved} for a heap of {heap}"
            );
        }
    });
}

/// More text keys than one 1 GiB allocation of 16-byte spans holds (2^26), built and
/// searched by prefix within one 4 GiB budget, and the prefix index alone within its
/// reservation. Before the segment rule, the prefix index refused them.
#[test]
#[ignore = "minutes, about 5 GB and 8 GB of scratch: cargo test --release -p everygraph-ingest --test heap_peak -- --ignored above_2_26"]
fn a_dictionary_above_2_26_keys_builds_and_searches_by_prefix() {
    let _alone = alone();
    scope(|| {
        let scratch = Files::new(
            std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
                .join(format!("heap-{}-above-2-26", std::process::id())),
        );
        let budget = 4_u64 << 30;
        let ledger = Budget::new(budget);
        let n = 96_000_000;
        let source = Synthetic {
            column: IdColumnType::Utf8,
            n,
            stream: 2 * n,
            make: short,
        };
        let start = counting::start();
        let built = build_dictionary(&source, &BuildOptions::default(), &ledger, &scratch).unwrap();
        let dict = built.dictionary;
        assert!(dict.len() > 1 << 26, "{} keys", dict.len());
        // `u1234567` and `u12345670`..`u12345679` are below `n`; most of them were drawn.
        let prefix = b"u1234567";
        assert!(dict.prefix_search(prefix, 100).unwrap().len() > 1);
        let heap = u64::try_from(counting::peak() - start).unwrap();
        let (index_heap, index_reserved) = prefix_index_peaks(&dict, prefix, budget);
        #[expect(clippy::print_stderr, reason = "the peaks are the test's report")]
        {
            eprintln!(
                "{} keys: build and index heap peak {heap} B, ledger peak {} B, budget {budget} B; \
                 index alone: heap peak {index_heap} B, reserved {index_reserved} B",
                dict.len(),
                ledger.peak()
            );
        }
        assert!(heap <= budget, "heap {heap} above the budget {budget}");
        assert!(index_heap <= index_reserved + (4 << 10));
    });
}

/// A zstd frame (RFC 8878 § 3.1.1) of the header `header` after its magic number and
/// of `blocks`, each its type (0 raw, 1 RLE, 2 compressed), the size its header
/// declares and its content.
fn zstd_frame(header: &[u8], blocks: &[(u32, usize, &[u8])]) -> Vec<u8> {
    let mut frame = vec![0x28, 0xb5, 0x2f, 0xfd];
    frame.extend_from_slice(header);
    for (i, &(kind, size, content)) in blocks.iter().enumerate() {
        let last = u32::from(i + 1 == blocks.len());
        let header = last | kind << 1 | u32::try_from(size).unwrap() << 3;
        frame.extend_from_slice(&header.to_le_bytes()[..3]);
        frame.extend_from_slice(content);
    }
    frame
}

/// A zstd frame holding `text` in raw blocks of 128 KiB, with the window descriptor
/// `window` (exponent `window >> 3` above 2^10, mantissa `window & 7`).
fn raw_frame(window: u8, text: &[u8]) -> Vec<u8> {
    let blocks: Vec<_> = text.chunks(128 << 10).map(|b| (0, b.len(), b)).collect();
    zstd_frame(&[0x00, window], &blocks)
}

/// The content of a compressed zstd block of `n` sequences and no literals (RFC 8878
/// § 3.1.1.3): each code in RLE mode, of 0 literals, offset value 1 and a match of 3
/// bytes, so that a sequence takes no bit; its offset is the second or the first
/// repeated one in turn, 4 then 1.
fn matches(n: u32) -> Vec<u8> {
    let mut block = vec![0];
    match n {
        0..128 => block.push(u8::try_from(n).unwrap()),
        128..0x7F00 => block.extend(u16::try_from(n + 0x8000).unwrap().to_be_bytes()),
        _ => {
            block.push(255);
            block.extend(u16::try_from(n - 0x7F00).unwrap().to_le_bytes());
        }
    }
    block.extend([0x54, 0, 0, 0, 1]);
    block
}

/// The content of a compressed zstd block of 128 KiB whose literals declare 131,057
/// bytes in four Huffman streams (RFC 8878 § 3.1.1.3.1) of all ones, in codes of one
/// bit (weights `[0x80, 0x10]`): `ruzstd` 0.9.1 decodes 1,048,460 literals before it
/// refuses their count.
fn huffman_overrun() -> Vec<u8> {
    let (regenerated, compressed) = (131_057_u64, 131_066_u64);
    let header = 2 | 3 << 2 | regenerated << 4 | compressed << 22;
    let mut block = header.to_le_bytes()[..5].to_vec();
    block.extend([0x80, 0x10]);
    let streams = 131_066 - 2 - 6;
    for _ in 0..3 {
        block.extend(u16::try_from(streams / 4).unwrap().to_le_bytes());
    }
    block.resize(block.len() + streams, 0xFF);
    block.push(0);
    block
}

/// The content of a compressed zstd block of 128 KiB of no literals and one sequence,
/// whose table of literal lengths (RFC 8878 § 4.1.1) runs zeros to the block's end:
/// `ruzstd` 0.9.1 lists a count for each before it refuses the table.
fn zero_runs() -> Vec<u8> {
    let mut block = vec![0x00, 0x01, 0x80, 0x10, 0xFE];
    block.resize(128 << 10, 0xFF);
    block
}

/// The content of a compressed zstd block that decodes to 294,916 bytes, more than
/// twice the 128 KiB it may (RFC 8878 § 3.1.1.2.4): 98,303 literals and two sequences
/// of codes 34, 10 and 52 in RLE mode (literals, offset and match lengths), the first
/// of 32,768 literals and a match of 65,539 bytes, the second of 65,535 and 131,074, at
/// offset 1,021. `ruzstd` 0.9.1 refuses the block after it holds its output.
fn overshoot() -> Vec<u8> {
    let literals = 98_303_u32;
    let mut block = (3 << 2 | literals << 4).to_le_bytes()[..3].to_vec();
    block.resize(3 + 98_303, b'x');
    block.extend([2, 0x54, 34, 10, 52]);
    // Each sequence's extra bits, offset's first, are read from the end of the stream,
    // the first sequence's first, down to a final 1.
    let second = u128::from(32_767_u16) | 0xFFFF << 15;
    let bits = second | 1 << 82;
    block.extend(&bits.to_le_bytes()[..11]);
    block
}

/// A zstd frame holding `text` with a window of 128 MiB (`0x88`), the most `ruzstd`
/// accepts.
fn frame_with_a_large_window(text: &[u8]) -> Vec<u8> {
    raw_frame(0x88, text)
}

/// `ruzstd` 0.9.1 reserves a frame's declared window when a decoder is reused for
/// another frame (`DecodeBuffer::reset`), not when a decoder is new: a reader that
/// reused decoders would request up to 128 MiB per frame decoded at once, outside the
/// ledger. The reader makes a decoder per frame; this fails if it reuses
/// one.
#[test]
fn zstd_frames_that_declare_a_large_window_do_not_get_it() {
    let _alone = alone();
    use std::io::Read;

    use everygraph_core::MemorySource;
    use everygraph_ingest::text::{TextOptions, TextReader};
    use ruzstd::decoding::{FrameDecoder, StreamingDecoder};

    if cfg!(miri) {
        return;
    }
    scope(|| {
        let one = frame_with_a_large_window(b"1 2\n");
        // What ruzstd does, pinned: if this changes, the reasoning above is to be redone.
        let ((), fresh) = peak_of(|| {
            let mut text = Vec::new();
            StreamingDecoder::new(one.as_slice())
                .unwrap()
                .read_to_end(&mut text)
                .unwrap();
            assert_eq!(text, b"1 2\n");
        });
        let ((), reused) = peak_of(|| {
            let mut decoder = FrameDecoder::new();
            decoder.reset(one.as_slice()).unwrap();
            decoder.reset(one.as_slice()).unwrap();
        });
        assert!(fresh < 1 << 20, "a new decoder took {fresh} bytes");
        assert!(
            reused >= 128 << 20,
            "a reused decoder took only {reused} bytes"
        );
        // The reader, on many such frames, which it decodes in parallel groups.
        let frames: Vec<u8> = (0..64)
            .flat_map(|i| frame_with_a_large_window(format!("{i} {}\n", i + 1).as_bytes()))
            .collect();
        let mut rows = 0;
        let ((), reader) = peak_of(|| {
            let text =
                TextReader::open(MemorySource::new(frames), &TextOptions::default()).unwrap();
            rows = text.read(|batch| batch.len()).unwrap().summary.rows;
        });
        assert_eq!(rows, 64);
        assert!(reader < 16 << 20, "the reader took {reader} bytes");
    });
}

/// `ruzstd` 0.9.1 takes the size that the literals of a block declare, up to 1 MiB, and
/// room for the sequences it declares, up to 98,047 of 12 bytes, whatever a block may
/// hold (128 KiB, of 3 bytes or more for each sequence): a decoder holds megabytes for a
/// frame of a few bytes that gives no row (the fuzz corpus entry `89775e72…`). The
/// reader walks the blocks of a frame before it makes a decoder for it, and refuses
/// these as damaged: it holds no more for them than for bytes it cannot read, also in
/// a read of many such frames.
#[test]
fn zstd_blocks_that_declare_more_than_they_hold_get_no_decoder() {
    let _alone = alone();
    use std::io::Read;

    use everygraph_core::MemorySource;
    use everygraph_ingest::text::{TextError, TextOptions, TextReader};
    use ruzstd::decoding::StreamingDecoder;

    if cfg!(miri) {
        return;
    }
    scope(|| {
        // A header with a dictionary id of 0, four empty raw blocks, then a compressed
        // block whose literals, one byte repeated, declare 805,926 bytes.
        let mut literals = vec![0x28, 0xb5, 0x2f, 0xfd, 0x5b];
        literals.extend_from_slice(&[0; 19]);
        literals.extend_from_slice(&[0x2d, 0, 0, 0x6d, 0xc2, 0xc4, 0, 0]);
        // A window of 128 KiB, then a compressed block of no literals and 98,047
        // sequences.
        let sequences = [
            0x28, 0xb5, 0x2f, 0xfd, 0x00, 0x38, 0x65, 0, 0, 0, 0xff, 0xff, 0xff, 0, 0x11, 0x22,
            0x33, 0x44, 0x55, 0x66, 0x77,
        ];
        // What ruzstd does, pinned: if this changes, the walk's checks are to be thought
        // again.
        let decode = |frame: &[u8]| {
            peak_of(|| {
                let mut text = Vec::new();
                let mut decoder = StreamingDecoder::new(frame).unwrap();
                decoder.read_to_end(&mut text).map(|_| text.len())
            })
        };
        let (decoded, decoder) = decode(&literals);
        assert_eq!(decoded.unwrap(), 805_926);
        assert!(decoder > 1 << 20, "a decoder took only {decoder} bytes");
        let (decoded, decoder) = decode(&sequences);
        assert!(decoded.is_err());
        assert!(decoder > 1 << 20, "a decoder took only {decoder} bytes");
        for frame in [&literals[..], &sequences[..]] {
            let (opened, reader) = peak_of(|| {
                TextReader::open(MemorySource::new(frame), &TextOptions::default()).map(drop)
            });
            assert!(
                matches!(opened, Err(TextError::Damaged { .. })),
                "{opened:?}"
            );
            assert!(reader < 4 << 10, "the reader took {reader} bytes");
        }
        // A frame the reader opens, then such frames, which a read would decode on
        // every thread at once.
        let valid = raw_frame(0x88, &b"1 2\n".repeat(600_000));
        for copies in [8, 512] {
            let mut bytes = valid.clone();
            for _ in 0..copies {
                bytes.extend_from_slice(&sequences);
            }
            let reader = TextReader::open(MemorySource::new(bytes), &TextOptions::default());
            let reader = reader.unwrap();
            let (read, held) = peak_of(|| reader.read(|batch| batch.len()).map(drop));
            assert!(matches!(read, Err(TextError::Damaged { .. })), "{read:?}");
            assert!(
                held < 4 << 10,
                "{copies} frames: the read took {held} bytes"
            );
        }
    });
}

/// The text reader holds no more than it reserves for a zstd frame whose Huffman
/// literals run past their count, or whose table runs zeros to the end of its block,
/// alone or after a frame of rows: [`TextReader::open_within`] refuses the frame as
/// damaged with at most 8 KiB beyond its ledger.
///
/// [`TextReader::open_within`]: everygraph_ingest::text::TextReader::open_within
#[test]
fn damaged_zstd_tables_hold_no_more_than_the_text_reader_reserves() {
    let _alone = alone();
    use everygraph_core::{Memory, MemorySource, Pages};
    use everygraph_ingest::text::{TextError, TextOptions, TextReader};

    if cfg!(miri) {
        return;
    }
    scope(|| {
        let lead = raw_frame(0x88, b"1 2\n2 3\n");
        for (name, block) in [
            ("Huffman literals", huffman_overrun()),
            ("runs of zeros", zero_runs()),
        ] {
            let frame = zstd_frame(&[0x00, 0x88], &[(2, block.len(), &block)]);
            for (place, bytes) in [
                ("alone", frame.clone()),
                ("after rows", [lead.clone(), frame].concat()),
            ] {
                let ledger = std::sync::Arc::new(ledger::Ledger::new(None, Pages::HEAP, None));
                let memory = Memory::from(ledger.clone());
                counting::start();
                let opened = TextReader::open_within(
                    MemorySource::new(bytes),
                    &TextOptions::default(),
                    &memory,
                );
                let phases = counting::untracked_by_phase();
                assert!(
                    matches!(opened, Err(TextError::Damaged { .. })),
                    "{name}, {place}: {:?}",
                    opened.map(drop)
                );
                assert!(
                    phases.iter().all(|p| p.1 <= 8 << 10),
                    "{name}, {place}: beyond the ledger {phases:?}"
                );
            }
        }
    });
}

/// A read of the whole text parses each piece in batches of at most a piece's rows, and
/// reserves no row for a blank line: a zstd frame of a few hundred bytes decodes to
/// megabytes of line ends (the fuzz find `crash-0e6c4bb9…`, now in the `text` corpus),
/// and a row of 16 bytes for each of them held 55.8 MB. 3 MiB of line ends, plain and in
/// a frame, and 4 MiB of short rows: the read holds less than twice the text, and the
/// decoder.
#[test]
fn a_read_reserves_rows_for_the_lines_that_hold_them_a_batch_at_a_time() {
    let _alone = alone();
    use everygraph_core::MemorySource;
    use everygraph_ingest::text::{TextOptions, TextReader};

    if cfg!(miri) {
        return;
    }
    scope(|| {
        let mut blank = b"1 2\n".to_vec();
        blank.resize(3 << 20, b'\n');
        blank.extend_from_slice(b"3 4\n");
        let short = b"1 2\n".repeat(1 << 20);
        for (what, text, compressed) in [
            ("blank lines", blank.clone(), false),
            ("blank lines in a zstd frame", raw_frame(0x88, &blank), true),
            ("short rows", short, false),
        ] {
            let plain = widen(if compressed { blank.len() } else { text.len() });
            let mut rows = 0;
            let ((), held) = peak_of(|| {
                let reader =
                    TextReader::open(MemorySource::new(&text[..]), &TextOptions::default());
                rows = reader.unwrap().read(|b| b.len()).unwrap().summary.rows;
            });
            assert!(rows >= 2, "{what}");
            // The decoder of a frame keeps up to its content in a ring that grows by doubling.
            let decoder = if compressed { 8 << 20 } else { 0 };
            assert!(
                held < 2 * plain + decoder,
                "{what}: {held} bytes held for {plain} bytes of text"
            );
        }
    });
}

/// The sample a text's layout is settled from is held within the ledger that
/// `TextReader::open_within` is given: 64 KiB for short lines; for rows of 700 kB, or one
/// row and line ends, two of the longest lines, with the sample before it while it is
/// copied; and for gzip and zstd of the same, what the source is read through: the
/// header of a gzip member with its longest fields, and the window of each zstd frame
/// the sample reaches (a frame of 1 KiB, then one of 8 MiB). A ledger one byte below
/// what the open took refuses it. The open gives back all it took but what the names of
/// a header hold (500,000 columns in one case): that stays reserved until the reader is
/// dropped.
#[test]
fn the_layout_sample_of_a_text_stays_within_its_ledger() {
    let _alone = alone();
    use everygraph_core::{Memory, MemorySource, Pages};
    use everygraph_ingest::build::BuildError;
    use everygraph_ingest::text::{TextError, TextOptions, TextReader};
    use flate2::{Compression, GzBuilder};
    use std::io::Write;

    /// The small vectors of the layout found: the positions of its columns.
    const UNRESERVED: u64 = 8 << 10;

    if cfg!(miri) {
        return;
    }
    scope(|| {
        let long = |first: &str| format!("{first}{}\n", "7".repeat(700_000));
        let short: String = (0..40_000).map(|i| format!("{i} {}\n", i + 1)).collect();
        let long = [long("1 2"), long("2 3"), long("3 4")].concat();
        let blank = format!("1 2\n{}", "\n".repeat(3 << 20));
        let gzip = |text: &str| support::gzip(text.as_bytes());
        let zstd = |text: &str| {
            ruzstd::encoding::compress_to_vec(
                text.as_bytes(),
                ruzstd::encoding::CompressionLevel::Fastest,
            )
        };
        let long_header = {
            let longest = |b: u8| vec![b; usize::from(u16::MAX)];
            let mut encoder = GzBuilder::new()
                .extra(longest(7))
                .filename(longest(b'n'))
                .comment(longest(b'c'))
                .write(Vec::new(), Compression::fast());
            encoder.write_all(long.as_bytes()).unwrap();
            encoder.finish().unwrap()
        };
        // A header of 500,000 names, the edge from the first column to the last, and two
        // rows of as many fields: the reader keeps the names of the two columns used.
        let header = format!("from,{}to\n", "a,".repeat(499_998));
        let line = |field: &str| format!("{}{field}\n", format!("{field},").repeat(499_999));
        let wide = [header, line("7"), line("7")].concat();
        let two_windows = [raw_frame(0x00, b"1 2\n"), raw_frame(0x68, long.as_bytes())].concat();
        let cases = [
            ("a header of many columns", wide.into_bytes(), 0),
            ("short lines", short.clone().into_bytes(), (64 << 10) + 1),
            ("long lines", long.clone().into_bytes(), (3 << 20) + 2),
            // One row in the sample at its largest, after 3 Mi empty lines: the layout
            // keeps no list of its lines.
            ("a row and line ends", blank.into_bytes(), (3 << 20) + 2),
            ("gzip, short lines", gzip(&short), 0),
            ("gzip, long lines", gzip(&long), 0),
            ("zstd, short lines", zstd(&short), 0),
            ("zstd, long lines", zstd(&long), 0),
            ("zstd, a small window then a large one", two_windows, 0),
            ("gzip, the longest header fields", long_header, 0),
        ];
        for (name, bytes, exact) in cases {
            let open = |limit: Option<u64>| {
                let ledger = std::sync::Arc::new(ledger::Ledger::new(limit, Pages::HEAP, None));
                let memory = Memory::from(ledger.clone());
                counting::start();
                let opened = TextReader::open_within(
                    MemorySource::new(bytes.as_slice()),
                    &TextOptions::default(),
                    &memory,
                );
                let phases = counting::untracked_by_phase();
                // What the names of a header hold, which the reader keeps reserved.
                let names = opened
                    .as_ref()
                    .ok()
                    .and_then(|r| r.layout().header.as_ref());
                let kept = names.map_or(0, |names| {
                    names.capacity() * size_of::<String>()
                        + names.iter().map(String::capacity).sum::<usize>()
                });
                assert_eq!(ledger.budget().used(), widen(kept), "{name}");
                let opened = opened.map(drop);
                assert_eq!(ledger.budget().used(), 0, "{name}");
                (opened, ledger.budget().peak(), phases, kept)
            };
            let (opened, peak, phases, kept) = open(None);
            opened.unwrap();
            assert_eq!(kept > 0, name == "a header of many columns", "{name}");
            #[expect(clippy::print_stderr, reason = "the bytes are the test's report")]
            {
                eprintln!(
                    "{name}: ledger peak {peak} B, beyond the ledger by phase {phases:?}, kept {kept} B"
                );
            }
            for (phase, beyond) in phases {
                assert!(
                    beyond <= UNRESERVED,
                    "{name}: {beyond} B beyond the ledger in {phase:?}"
                );
            }
            if exact > 0 {
                assert_eq!(peak, exact, "{name}");
            }
            assert!(open(Some(peak)).0.is_ok(), "{name}");
            let refused = open(Some(peak - 1)).0.expect_err("a ledger one byte short");
            assert!(matches!(refused, TextError::Budget(_)), "{name}: {refused}");
            // To a build that opens its input so, a refusal for memory too: not an input
            // that cannot be read.
            assert!(
                matches!(BuildError::from(refused), BuildError::Budget(_)),
                "{name}"
            );
        }
    });
}

/// A block is parsed in the buffers made for it, whatever its lines
/// (`TextReader::read_block_into`): a line of 200,000 fields keeps the fields up to the
/// highest column used, not a place for each (4.8 MB a line).
#[test]
fn a_line_of_many_fields_is_parsed_in_the_buffers_of_its_block() {
    let _alone = alone();
    use everygraph_core::{MemorySource, Pages};
    use everygraph_ingest::text::{TextOptions, TextReader};

    if cfg!(miri) {
        return;
    }
    scope(|| {
        let row: Vec<String> = (0..200_000).map(|i| (i % 10).to_string()).collect();
        let row = row.join(" ");
        let text = format!("{row}\n{row}\n{row}\n");
        let reader =
            TextReader::open(MemorySource::new(text.as_bytes()), &TextOptions::default()).unwrap();
        let mut buffers = reader.block_buffers(Pages::HEAP);
        let mut rows = 0;
        let ((), heap) = peak_of(|| {
            for block in 0..reader.blocks().unwrap().unwrap() {
                let mut pieces = reader.read_block_into(block, &mut buffers).unwrap();
                while let Some(batch) = pieces.next() {
                    rows += batch.len();
                }
            }
        });
        assert_eq!(rows, 3);
        assert!(heap < 4 << 10, "{heap} bytes beyond the buffers");
    });
}

/// The tallies of a first pass hold no more heap than the plan counts for them
/// (`build::needs::tallies_bytes`): each block's counts, the first problems kept, the
/// problems of the block being added to them, and, while they are summarized, the
/// problems moved to their blocks and the summary's. Each problem with a full excerpt
/// and a long column name, the blocks recorded last to first and then again.
#[test]
fn the_tallies_hold_no_more_heap_than_they_count() {
    let _alone = alone();
    use everygraph_core::{MemorySource, Pages};
    use everygraph_ingest::hooks::open_with_chunk;
    use everygraph_ingest::text::{Header, IdType, OnInvalid, TextOptions};

    if cfg!(miri) {
        return;
    }
    scope(|| {
        let name = |c: char| c.to_string().repeat(1_000);
        let mut text = format!("{}\t{}\n", name('a'), name('b'));
        for i in 0..600 {
            // The target is not a number: a problem in the column named `bbb…`.
            text.push_str(&format!("{i}\t{}\n", "z".repeat(300)));
        }
        let options = TextOptions {
            header: Header::Present,
            ids: IdType::Integer,
            on_invalid: OnInvalid::Skip,
            ..TextOptions::default()
        };
        let reader =
            open_with_chunk(MemorySource::new(text.into_bytes()), &options, 1 << 12).unwrap();
        let blocks = reader.blocks().unwrap().expect("plain text");
        assert!(blocks > 8, "{blocks} blocks");
        let mut buffers = reader.block_buffers(Pages::HEAP);
        let (tally, problems) = (reader.tally_bytes(), reader.problems_bytes());
        // And the fields of a line that each piece read lists: 8 of 24 bytes.
        let counts = widen(blocks) * tally + 8 * 24;
        let start = counting::start();
        let mut tallies = reader.tallies(blocks);
        for block in (0..blocks).rev().chain(0..blocks) {
            let read = reader.read_block_into(block, &mut buffers).unwrap().tally();
            tallies.record(block, read);
        }
        let recorded = u64::try_from(counting::peak() - start).unwrap();
        let summary = reader.summarize(tallies.into_tallies()).unwrap();
        let summarized = u64::try_from(counting::peak() - start).unwrap();
        assert_eq!(summary.invalid_rows, 600);
        assert_eq!(summary.problems.len(), 10);
        assert!(
            recorded <= counts + 2 * problems,
            "recorded: {recorded} bytes, counted {counts} + 2 × {problems}"
        );
        assert!(
            summarized <= counts + 4 * problems,
            "summarized: {summarized} bytes, counted {counts} + 4 × {problems}"
        );
    });
}

/// The heap of whole builds, against their budget: a directed and an undirected random
/// graph, built in memory. Printed, so that two revisions of the build can be
/// compared.
#[test]
fn the_heap_of_a_build_stays_within_its_budget() {
    let _alone = alone();
    // Miri checks the counting allocator in `the_heap_stays_within_the_budget`.
    if cfg!(miri) {
        return;
    }
    use everygraph_core::{Memory, MemorySource};
    use everygraph_format::container::Provenance;
    use everygraph_ingest::build::{BuildOptions, GraphOptions, Silent, build};
    use everygraph_ingest::ids::MemoryScratch;
    use everygraph_ingest::text::{TextOptions, TextReader};

    scope(|| {
        let nodes = 50_000_u64;
        let text: String = (0..400_000_u64)
            .map(|i| {
                let (u, v) = (splitmix(2 * i) % nodes, splitmix(2 * i + 1) % nodes);
                format!("{u} {v}\n")
            })
            .collect();
        for directed in [false, true] {
            let budget = 256_u64 << 20;
            let ledger = std::sync::Arc::new(Budget::new(budget));
            let memory = Memory::from(ledger.clone());
            let source = MemorySource::new(text.as_bytes());
            let reader = TextReader::open(source, &TextOptions::default()).unwrap();
            let graph = GraphOptions {
                directed,
                ..GraphOptions::default()
            };
            let options = BuildOptions::new(graph, NonZeroUsize::new(4).unwrap());
            let start = counting::start();
            let sink = MemorySource::new(Vec::with_capacity(16 << 20));
            let built = build(&reader, &options, &memory, &MemoryScratch, sink, &Silent).unwrap();
            let (sink, _) = built.commit(Provenance::default()).unwrap();
            let heap = counting::peak() - start;
            #[expect(clippy::print_stderr, reason = "the peak is the test's report")]
            {
                eprintln!(
                    "build, directed {directed}: heap peak {heap} B, ledger peak {} B, file {} B",
                    ledger.peak(),
                    sink.into_inner().len()
                );
            }
            assert!(
                u64::try_from(heap).unwrap() <= budget,
                "heap {heap} above the budget {budget}"
            );
        }
    });
}

/// One build of [`every_reservation_of_a_build_covers_its_heap`].
#[derive(Clone, Copy, Debug)]
struct Build {
    /// Text keys (`k17`) instead of integers.
    text: bool,
    /// Half the rows end at one of eight hubs.
    hubs: bool,
    /// A weight column, so that every item carries one.
    weight: bool,
    /// A time column after it.
    time: bool,
    directed: bool,
    duplicates: everygraph_ingest::build::Duplicates,
    threads: usize,
    /// Items held in memory at most: below the items, the build spills.
    resident_items: u64,
    /// Out-list entries the transposition reads per block at least.
    transpose_block: u64,
    /// Whether the mapped rows may be kept between passes.
    cache_rows: bool,
    /// Bytes of a block of the text, of its longest line and three rows a piece
    /// (`open_with_chunk`); 0 for the product's sizes.
    chunk: usize,
}

const NODES: u64 = 50_000;
const ROWS: u64 = 400_000;

/// The edge list of `build`: `ROWS` rows over `NODES` nodes, with repeated rows.
fn edge_list(build: &Build) -> String {
    use std::fmt::Write;
    let mut text = String::new();
    for i in 0..ROWS {
        let (a, b) = (splitmix(2 * i), splitmix(2 * i + 1));
        let u = a % NODES;
        let v = if build.hubs && b % 2 == 0 {
            b % 8
        } else {
            b % NODES
        };
        let key = |x: u64| {
            if build.text {
                format!("k{x}")
            } else {
                x.to_string()
            }
        };
        let _ = write!(text, "{} {}", key(u), key(v));
        if build.weight {
            let _ = write!(text, " {}", a % 100);
        }
        if build.time {
            let _ = write!(text, " {}", 1_600_000_000 + b % 100_000);
        }
        text.push('\n');
    }
    text
}

/// Runs `build` under a ledger in a scope of the counting allocator, on a pool of its
/// threads: returns the heap beyond the ledger by phase, and the purposes whose
/// reservations the build's plan (`everygraph_ingest::build::needs`) left out.
fn untracked_heap(build: &Build, text: &str) -> (Vec<(&'static str, u64)>, Vec<String>) {
    use everygraph_core::{Memory, MemorySource, Pages};
    use everygraph_format::container::Provenance;
    use everygraph_format::verify::{Depth, verify};
    use everygraph_ingest::build::{BuildOptions, GraphOptions, Sample, Silent, needs};
    use everygraph_ingest::hooks::{BUILD_TUNING, build_tuned};
    use everygraph_ingest::text::{TextOptions, TextReader};

    let threads = NonZeroUsize::new(build.threads).unwrap();
    counting::scope(threads, || {
        let scratch = Files::new(
            std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
                .join(format!("heap-{}-reservations", std::process::id())),
        );
        let text_options = TextOptions {
            weight: build.weight.then(|| 2.into()),
            time: build.time.then(|| (2 + usize::from(build.weight)).into()),
            ..TextOptions::default()
        };
        let source = MemorySource::new(text.as_bytes());
        let reader = match build.chunk {
            0 => TextReader::open(source, &text_options),
            chunk => everygraph_ingest::hooks::open_with_chunk(source, &text_options, chunk),
        }
        .unwrap();
        let graph = GraphOptions {
            directed: build.directed,
            duplicates: build.duplicates,
            ..GraphOptions::default()
        };
        let options = BuildOptions::new(graph, threads);
        let tuning = everygraph_ingest::hooks::BuildTuning {
            resident_items: build.resident_items,
            transpose_block: build.transpose_block,
            cache_rows: build.cache_rows,
            ..BUILD_TUNING
        };
        let needs = needs(&Sample::of(&reader).unwrap().unwrap(), &options, u64::MAX);
        // The least of the plan: its largest stage, each holder at its least.
        let least = needs
            .stages
            .iter()
            .map(|s| s.needs.iter().map(|n| n.least).sum::<u64>())
            .max()
            .unwrap();
        let ledger = std::sync::Arc::new(ledger::Ledger::new(None, Pages::HEAP, None));
        let memory = Memory::from(ledger.clone());
        let sink = MemorySource::new(Vec::with_capacity(32 << 20));
        counting::start();
        let built =
            build_tuned(&reader, &options, &memory, &scratch, sink, &Silent, &tuning).unwrap();
        let (sink, _) = built.commit(Provenance::default()).unwrap();
        let mut phases = counting::untracked_by_phase();
        // The file, read back as `verify --deep` reads it.
        let checking = Memory::from(std::sync::Arc::new(ledger::Ledger::new(
            None,
            Pages::HEAP,
            None,
        )));
        counting::start();
        let checked = verify(&sink, Depth::Deep, &checking).unwrap();
        phases.extend(counting::untracked_by_phase());
        assert!(checked.problems.is_empty(), "{checked:?}");
        drop(sink);
        let report = ledger.budget().report();
        let peak = |purpose: &str| {
            report
                .purposes
                .iter()
                .find(|p| p.purpose == purpose)
                .map_or(0, |p| p.peak)
        };
        let planned = ["text blocks in flight", "block digests"];
        let unplanned = (planned.iter().map(|p| peak(p)).sum::<u64>() > least)
            .then(|| format!("{planned:?} above the least of the plan, {least}"));
        (phases, unplanned.into_iter().collect())
    })
}

/// Every reservation of a build covers the heap it is for: in every phase, the heap the
/// build holds beyond its ledger stays within [`UNRESERVED`], over builds that reach
/// each sizing rule of the crate (text blocks, the dictionary, spills, the buckets, the
/// columns of an edge, the transposition, the statistics, the events) and the sizes of
/// the format's sections they hold; and so does `verify --deep` of the file built. A rule that reserves less than its buffer holds
/// shows here, at the sizes below, as the buffer's bytes beyond the ledger.
#[test]
fn every_reservation_of_a_build_covers_its_heap() {
    let _alone = alone();
    use everygraph_ingest::build::Duplicates::{Collapse, Events, Sum};

    /// What a build may hold without a reservation: small vectors of the control flow
    /// and of the file's metadata, at most 15 KiB in these builds (exploratory).
    /// About twice that, because the unreserved vectors of up to 4 threads can add up
    /// on these pools. A buffer that a rule under-reserves by 100 KiB still shows.
    const UNRESERVED: u64 = 32 << 10;

    if cfg!(miri) {
        return;
    }
    let plain = Build {
        text: false,
        hubs: false,
        weight: false,
        time: false,
        directed: false,
        duplicates: Events,
        threads: 4,
        resident_items: u64::MAX,
        transpose_block: 1 << 18,
        cache_rows: true,
        chunk: 0,
    };
    let builds = [
        plain,
        Build {
            text: true,
            chunk: 64 << 10,
            ..plain
        },
        // Four stored columns through the transposition, a block of out-lists in flight
        // for each of four threads.
        Build {
            weight: true,
            time: true,
            directed: true,
            duplicates: Sum,
            transpose_block: 1 << 10,
            ..plain
        },
        Build {
            directed: true,
            cache_rows: false,
            ..plain
        },
        Build {
            text: true,
            directed: true,
            threads: 2,
            resident_items: ROWS / 5,
            ..plain
        },
        Build {
            hubs: true,
            weight: true,
            time: true,
            duplicates: Sum,
            threads: 1,
            ..plain
        },
        Build {
            time: true,
            directed: true,
            duplicates: Sum,
            resident_items: ROWS / 4,
            ..plain
        },
        Build {
            weight: true,
            directed: true,
            resident_items: ROWS * 3 / 10,
            cache_rows: false,
            ..plain
        },
        Build {
            hubs: true,
            directed: true,
            duplicates: Collapse,
            transpose_block: 1 << 10,
            threads: 3,
            ..plain
        },
    ];
    let mut failures = Vec::new();
    for build in builds {
        let text = edge_list(&build);
        let (phases, unplanned) = untracked_heap(&build, &text);
        #[expect(clippy::print_stderr, reason = "the bytes are the test's report")]
        {
            eprintln!("{build:?}: beyond the ledger by phase {phases:?}");
        }
        failures.extend(
            phases
                .iter()
                .filter(|p| p.1 > UNRESERVED)
                .map(|p| format!("{build:?}: {} B beyond the ledger in {:?}", p.1, p.0)),
        );
        failures.extend(unplanned.into_iter().map(|u| format!("{build:?}: {u}")));
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The transposition holds no heap beyond its ledger where the ledger holds fewer blocks
/// of out-lists in flight than it has threads: the in-adjacency of a directed graph with
/// a weight and a time, added on 4 threads in blocks of 65,536 entries, in ledgers from
/// its peak with no limit down, an eighth of it at a time, to the first that is refused,
/// then from the least that holds it up, 48 KiB at a time.
#[test]
fn the_transposition_in_a_small_ledger_holds_no_heap_beyond_it() {
    let _alone = alone();
    use everygraph_core::{Memory, MemorySource, Pages};
    use everygraph_format::container::Provenance;
    use everygraph_ingest::build::{BuildError, BuildOptions, GraphOptions, Silent};
    use everygraph_ingest::hooks::{BUILD_TUNING, add_tuned, build_tuned};
    use everygraph_ingest::text::{TextOptions, TextReader};

    const UNRESERVED: u64 = 32 << 10;
    if cfg!(miri) {
        return;
    }
    let case = Build {
        text: false,
        hubs: false,
        weight: true,
        time: true,
        directed: true,
        duplicates: everygraph_ingest::build::Duplicates::Sum,
        threads: 4,
        resident_items: u64::MAX,
        transpose_block: 1 << 16,
        cache_rows: true,
        chunk: 0,
    };
    let text = edge_list(&case);
    let threads = NonZeroUsize::new(case.threads).unwrap();
    let tuning = everygraph_ingest::hooks::BuildTuning {
        transpose_block: case.transpose_block,
        ..BUILD_TUNING
    };
    let scratch = Files::new(
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("heap-{}-transposition", std::process::id())),
    );
    let without = {
        let text_options = TextOptions {
            weight: Some(2.into()),
            time: Some(3.into()),
            ..TextOptions::default()
        };
        let reader = TextReader::open(MemorySource::new(text.as_bytes()), &text_options).unwrap();
        let graph = GraphOptions {
            directed: true,
            duplicates: case.duplicates,
            ..GraphOptions::default()
        };
        let mut options = BuildOptions::new(graph, threads);
        options.in_adjacency = false;
        let sink = MemorySource::new(Vec::new());
        let memory = Memory::unlimited();
        let built = build_tuned(&reader, &options, &memory, &scratch, sink, &Silent, &tuning);
        built
            .unwrap()
            .commit(Provenance::default())
            .unwrap()
            .0
            .into_inner()
    };
    let add = |limit: Option<u64>| {
        counting::scope(threads, || {
            let ledger = std::sync::Arc::new(ledger::Ledger::new(limit, Pages::HEAP, None));
            let memory = Memory::from(ledger.clone());
            // Room for the file with its in-adjacency: the sink does not grow.
            let mut bytes = Vec::with_capacity(4 * without.len());
            bytes.extend_from_slice(&without);
            counting::start();
            let added = add_tuned(
                MemorySource::new(bytes),
                &memory,
                &scratch,
                threads,
                &Silent,
                &tuning,
            );
            let phases = counting::untracked_by_phase();
            (added.map(|_| ()), ledger.budget().peak(), phases)
        })
    };
    // Whether a ledger of `limit` holds the transposition: then with no heap beyond it.
    let holds = |limit: u64| {
        let (added, _, phases) = add(Some(limit));
        match added {
            Ok(()) => {}
            Err(BuildError::Budget(_)) => return false,
            Err(e) => panic!("{e}"),
        }
        for (phase, beyond) in phases {
            assert!(
                beyond <= UNRESERVED,
                "a ledger of {limit}: {beyond} B beyond it in {phase}"
            );
        }
        true
    };
    let (added, peak, _) = add(None);
    added.unwrap();
    let (mut refused, mut held) = (0, peak);
    for eighths in (1..8).rev() {
        let limit = peak / 8 * eighths;
        if !holds(limit) {
            refused = limit;
            break;
        }
        held = limit;
    }
    assert!(held <= peak / 8 * 6, "the least ledger is {held} of {peak}");
    // The least ledger that holds it, then every 48 KiB above it for 1.5 MiB: the
    // ledgers in which the cut fits only with fewer blocks in flight than threads.
    while held - refused > 32 << 10 {
        let limit = refused + (held - refused) / 2;
        if holds(limit) {
            held = limit;
        } else {
            refused = limit;
        }
    }
    for step in 1..=32 {
        assert!(holds(held + step * (48 << 10)), "{step} steps above {held}");
    }
}

/// Parquet files whose headers declare sizes far above their length (issue #33): the
/// reader refuses them before it allocates anything of the declared size.
#[test]
fn parquet_sizes_a_file_declares_are_not_allocated() {
    let _alone = alone();
    use everygraph_core::{Memory, MemorySource};
    use everygraph_ingest::parquet::{ParquetError, ParquetOptions, ParquetReader};
    use everygraph_ingest::text::ColumnSelector;
    use support::parquet::Crafted;

    if cfg!(miri) {
        return;
    }
    scope(|| {
        let file = Crafted::of(&(0..100).collect::<Vec<i64>>());
        let mut hostile = vec![
            Crafted {
                dictionary: Some((vec![0; 16], i32::MAX)),
                ..file.clone()
            },
            Crafted {
                declared_groups: Some(1 << 40),
                ..file.clone()
            },
        ];
        for codec in [0, 1, 2, 6] {
            hostile.push(Crafted {
                codec,
                declared_uncompressed: i32::MAX,
                ..file.clone()
            });
        }
        let options = ParquetOptions {
            source: Some(ColumnSelector::Index(0)),
            target: Some(ColumnSelector::Index(0)),
            ..ParquetOptions::default()
        };
        for crafted in hostile {
            let bytes = crafted.bytes();
            let mut result = None;
            let ((), peak) = peak_of(|| {
                let opened =
                    ParquetReader::open(MemorySource::new(bytes), &options, &Memory::unlimited());
                result = Some(matches!(opened, Err(ParquetError::InvalidInput(_))));
            });
            assert_eq!(result, Some(true), "{crafted:?}");
            // Each declares 2 GiB or more; threads of the pool that first take part hold a
            // little.
            assert!(peak < 1 << 20, "{crafted:?}: {peak} bytes");
        }
    });
}

/// The heap of Parquet reads against their ledger, at every allocation: what the reader
/// holds beyond what it reserved stays below a few kilobytes (the parallel facade's
/// vectors, the counts it returns), for tables of strings and numbers, in every codec
/// and both page versions, for a column whose dictionary overflows into plain pages of
/// more than 1 MiB (`parquet` then holds a page of each encoding besides the one it
/// reads), and for the files of production writers (`tests/parquet/`).
#[test]
fn the_heap_of_a_parquet_read_stays_within_its_ledger() {
    let _alone = alone();
    /// What a read may hold without a reservation: 2.4 KiB at most in these reads
    /// (exploratory, #33).
    const UNRESERVED: u64 = 8 << 10;

    use std::path::Path;

    use everygraph_core::{Memory, MemorySource, Pages};
    use everygraph_ingest::parquet::{ParquetOptions, ParquetReader};
    use everygraph_ingest::text::{Batch, ColumnSelector, OnInvalid};
    use parquet::basic::Compression;
    use support::parquet::{Ids, Table, TimeType, Writing, gzip};

    if cfg!(miri) {
        return;
    }
    scope(|| {
        let n = 50_000_u64;
        let key = |i: u64| Some(format!("node-{}", splitmix(i) % 20_000).into_bytes());
        let strings = Table {
            ids: Ids::Strings(
                (0..n).map(|i| key(2 * i)).collect(),
                (0..n).map(|i| key(2 * i + 1)).collect(),
            ),
            weight: Some((0..n).map(|i| (i % 13 != 0).then_some(i as f64)).collect()),
            time: Some((
                TimeType::Nanos,
                (0..n)
                    .map(|i| Some(i.cast_signed() * 1_000_000_007))
                    .collect(),
            )),
            kind: Some(
                (0..n)
                    .map(|i| Some(vec![b'a' + (i % 3) as u8; 1 + (i % 50) as usize]))
                    .collect(),
            ),
            optional: true,
        };
        let numbers = Table {
            ids: Ids::Int64(
                (0..n)
                    .map(|i| Some((splitmix(i) % 1_000_000).cast_signed()))
                    .collect(),
                (0..n).map(|i| Some(i.cast_signed())).collect(),
            ),
            weight: None,
            time: None,
            kind: None,
            optional: false,
        };
        let mut files = Vec::new();
        for (table, delta) in [
            (&strings, false),
            (&strings, true),
            (&numbers, true),
            (&numbers, false),
        ] {
            for (compression, v2, dictionary) in [
                (Compression::UNCOMPRESSED, false, true),
                (Compression::SNAPPY, true, false),
                (gzip(), false, false),
                (Compression::SNAPPY, false, true),
            ] {
                let writing = Writing {
                    compression,
                    v2,
                    dictionary,
                    delta,
                    split: true,
                    rows_per_page: 3000,
                    rows_per_group: 20_000,
                    ..Writing::default()
                };
                let options = ParquetOptions {
                    weight: table.weight.as_ref().map(|_| ColumnSelector::from("w")),
                    time: table.time.as_ref().map(|_| ColumnSelector::from("t")),
                    kind: table.kind.as_ref().map(|_| ColumnSelector::from("k")),
                    on_invalid: OnInvalid::Skip,
                    ..ParquetOptions::default()
                };
                files.push((
                    format!("{compression:?} v2 {v2} dictionary {dictionary} delta {delta}"),
                    table.write(&writing),
                    options,
                ));
            }
        }
        // Pages of 40,000 strings in `DELTA_BYTE_ARRAY`: the lengths of a page's values, which
        // the decoder reads at once, are most of what it holds.
        files.push((
            "delta, pages of 40,000 strings".to_owned(),
            strings.write(&Writing {
                delta: true,
                dictionary: false,
                rows_per_page: 40_000,
                rows_per_group: 50_000,
                ..Writing::default()
            }),
            ParquetOptions {
                weight: Some(ColumnSelector::from("w")),
                time: Some(ColumnSelector::from("t")),
                kind: Some(ColumnSelector::from("k")),
                on_invalid: OnInvalid::Skip,
                ..ParquetOptions::default()
            },
        ));
        // 700,000 ids from 4,000 keys, a dictionary page of 48 KB and indices of 12 bits in
        // a page of 1.05 MB; then distinct ids, past the dictionary's 64 KiB, in plain pages
        // of 1.5 MB.
        let fallback = |i: u64| {
            Some(if i < 700_000 {
                format!("k{:07}", splitmix(i) % 4000).into_bytes()
            } else {
                format!("u{i:011}").into_bytes()
            })
        };
        let fallback = Table {
            ids: Ids::Strings(
                (0..920_000).map(fallback).collect(),
                (0..920_000).map(|i| fallback(i ^ 1)).collect(),
            ),
            weight: None,
            time: None,
            kind: None,
            optional: false,
        };
        files.push((
            "dictionary, then plain pages of 1.5 MB".to_owned(),
            fallback.write(&Writing {
                dictionary: true,
                dictionary_bytes: 64 << 10,
                page_bytes: 1_500_000,
                ..Writing::default()
            }),
            ParquetOptions::default(),
        ));
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parquet");
        for name in [
            "duckdb-zstd.parquet",
            "polars-zstd.parquet",
            "pyarrow-zstd-v2.parquet",
            "duckdb-strings-v2.parquet",
        ] {
            let options = ParquetOptions {
                source: Some(ColumnSelector::from("src")),
                target: Some(ColumnSelector::from("dst")),
                weight: Some(ColumnSelector::from("w")),
                time: Some(ColumnSelector::from("t")),
                kind: Some(ColumnSelector::from("name")),
                on_invalid: OnInvalid::Skip,
                ..ParquetOptions::default()
            };
            files.push((
                name.to_owned(),
                std::fs::read(dir.join(name)).unwrap(),
                options,
            ));
        }
        for (name, bytes, options) in files {
            let ledger = std::sync::Arc::new(ledger::Ledger::new(None, Pages::HEAP, None));
            let memory = Memory::from(ledger.clone());
            let source = MemorySource::new(bytes);
            counting::start();
            let reader = ParquetReader::open(source, &options, &memory).unwrap();
            let rows = reader.read(&memory, Batch::len).unwrap().summary.rows;
            let phases = counting::untracked_by_phase();
            #[expect(clippy::print_stderr, reason = "the peaks are the test's report")]
            {
                eprintln!(
                    "{name}: {rows} rows, ledger peak {} B, beyond it {phases:?}",
                    ledger.budget().peak()
                );
            }
            assert!(rows > 0);
            assert!(
                phases.iter().all(|p| p.1 <= UNRESERVED),
                "{name}: beyond the ledger {phases:?}"
            );
            drop(reader);
            assert_eq!(ledger.budget().used(), 0, "{name}");
        }
    });
}

/// What `ruzstd` 0.9.1 holds for a zstd Parquet page stays within the reservation of
/// its decompressor: for a valid page whose blocks declare 43,689 then 43,690
/// sequences, where its list of sequences doubles (the old list beside the new one,
/// 1.57 MB, from a frame of 48 bytes); for damaged pages that decode to 64 MiB
/// while their header declares 32 KiB, in a window of 128 MiB or in one segment; and
/// for blocks whose Huffman literals run past their count or whose table runs zeros to
/// its end, alone in a page or after the valid page's blocks; and for a dictionary page
/// of 4.26 MiB before a data page of 5 bytes, whose decoder needs the window of the
/// dictionary page.
#[test]
fn a_zstd_page_holds_no_more_than_its_decompressor_reserves() {
    let _alone = alone();
    use everygraph_core::{Memory, MemorySource, Pages};
    use everygraph_ingest::parquet::{ParquetError, ParquetOptions, ParquetReader};
    use everygraph_ingest::text::{Batch, ColumnSelector};
    use support::parquet::Crafted;

    if cfg!(miri) {
        return;
    }
    scope(|| {
        // 15 bytes, then 87,379 matches of 3: 262,152 bytes, 32,769 values of 8 bytes, in
        // a window of 128 MiB.
        let (first, second) = (matches(43_689), matches(43_690));
        let lead = [
            (0, 15, &b"abcdefghijklmno"[..]),
            (2, first.len(), &first[..]),
            (2, second.len(), &second[..]),
        ];
        let valid = zstd_frame(&[0x00, 0x88], &lead);
        let (overrun, zeros) = (huffman_overrun(), zero_runs());
        let alone = |block: &[u8]| zstd_frame(&[0x00, 0x88], &[(2, block.len(), block)]);
        let after = |block: &[u8]| {
            let mut blocks = lead.to_vec();
            blocks.push((2, block.len(), block));
            zstd_frame(&[0x00, 0x88], &blocks)
        };
        let page = |frame: Vec<u8>, values: i32| Crafted {
            codec: 6,
            declared_uncompressed: values * 8,
            declared_compressed: i32::try_from(frame.len()).unwrap(),
            page: frame,
            values,
            rows: i64::from(values),
            ..Crafted::of(&[])
        };
        // 64 MiB of RLE blocks, in a window of 128 MiB, or in one segment that declares
        // them.
        let rle = vec![(1, 32 << 10, &b"x"[..]); 2048];
        let damaged = zstd_frame(&[0x00, 0x88], &rle);
        let segment = zstd_frame(&[0xa0, 0, 0, 0, 4], &rle);
        // Raw blocks, then an RLE block of as many bytes as the frame adds to them: a
        // page of 558,080 values of 8 bytes that states one size, as the file writes it,
        // 8 KiB more than its decoder's ring holds before it doubles.
        let values = vec![b'x'; 4_464_640 - 115];
        let mut blocks: Vec<_> = values.chunks(128 << 10).map(|b| (0, b.len(), b)).collect();
        blocks.push((1, 115, b"x"));
        let dictionary = zstd_frame(&[0x00, 0x88], &blocks);
        assert_eq!(dictionary.len(), 4_464_640);
        // One index of 20 bits, 0, in a run (`RLE_DICTIONARY`).
        let index = [20, 2, 0, 0, 0];
        let indices = zstd_frame(&[0x00, 0x00], &[(0, 5, &index)]);
        let dictionary = Crafted {
            declared_uncompressed: 5,
            declared_compressed: i32::try_from(indices.len()).unwrap(),
            page: indices,
            values: 1,
            rows: 1,
            dictionary: Some((dictionary, 558_080)),
            codec: 6,
            ..Crafted::of(&[])
        };
        let options = ParquetOptions {
            source: Some(ColumnSelector::Index(0)),
            target: Some(ColumnSelector::Index(0)),
            ..ParquetOptions::default()
        };
        for (name, file, rows) in [
            ("a dictionary page", dictionary, Some(1)),
            ("valid", page(valid, 32_769), Some(32_769)),
            ("damaged", page(damaged, 4096), None),
            ("one segment", page(segment, 4096), None),
            ("Huffman literals", page(alone(&overrun), 4096), None),
            (
                "Huffman literals after",
                page(after(&overrun), 32_769),
                None,
            ),
            ("runs of zeros", page(alone(&zeros), 4096), None),
            ("runs of zeros after", page(after(&zeros), 32_769), None),
        ] {
            let ledger = std::sync::Arc::new(ledger::Ledger::new(None, Pages::HEAP, None));
            let memory = Memory::from(ledger.clone());
            let source = MemorySource::new(file.bytes());
            counting::start();
            let reader = ParquetReader::open(source, &options, &memory).unwrap();
            let read = reader.read(&memory, Batch::len).map(|r| r.summary.rows);
            let phases = counting::untracked_by_phase();
            match rows {
                Some(rows) => assert_eq!(read.unwrap(), rows, "{name}"),
                None => assert!(
                    matches!(read, Err(ParquetError::InvalidInput(_))),
                    "{read:?}"
                ),
            }
            assert!(
                phases.iter().all(|p| p.1 <= 8 << 10),
                "{name}: beyond the ledger {phases:?}"
            );
        }
    });
}

/// What `ruzstd` 0.9.1 holds to decode a frame, alone, stays within what both readers
/// reserve for it (`zstd_decoder`), on frames that drive its terms: in a window of
/// 9 MiB, its ring at its largest for valid blocks, with its old ring beside it; in
/// one of 4 MiB, its ring doubled by a block that passes 128 KiB; in one of 128 KiB,
/// its lists of sequences doubled, then the literals of a damaged block; and the tables
/// of a frame of `ruzstd`'s own encoder. The first three come within less than the
/// terms they drive of the bound: without one of them, the bound is below them.
#[test]
fn a_zstd_decoder_holds_no_more_than_its_bound() {
    let _alone = alone();
    use everygraph_ingest::hooks::zstd_decoder;
    use ruzstd::decoding::StreamingDecoder;

    if cfg!(miri) {
        return;
    }
    scope(|| {
        let text: Vec<u8> = (0..1_000_000_u64)
            .flat_map(|i| format!("{i} {}\n", i * 7_919 % 1_000_003).into_bytes())
            .collect();
        let ring = raw_frame(0x69, &text[..73 << 17]);
        let (first, second) = (matches(43_689), matches(43_690));
        let (overshoot, overrun) = (overshoot(), huffman_overrun());
        let mut past = vec![(0, 128 << 10, &text[..128 << 10]); 32];
        past.push((2, overshoot.len(), &overshoot[..]));
        let lists = [
            (0, 15, &b"abcdefghijklmno"[..]),
            (2, first.len(), &first[..]),
            (2, second.len(), &second[..]),
            (2, overrun.len(), &overrun[..]),
        ];
        let encoded = ruzstd::encoding::compress_to_vec(
            &text[..],
            ruzstd::encoding::CompressionLevel::Fastest,
        );
        // The window of a frame that is not one segment (RFC 8878 § 3.1.1.1.2).
        assert_eq!(encoded[4] & 0x20, 0);
        let base = 1_u64 << (10 + (encoded[5] >> 3));
        let window = base + base / 8 * u64::from(encoded[5] & 7);
        // The least term each case drives that the bound less it is below the peak: the
        // old ring less the damaged literals, 5.25 MiB; the ring's growth past the
        // window, 4 MiB; the ring of a window of 128 KiB, 768 KiB.
        for (name, frame, history, within) in [
            ("the ring", ring, 9 << 20, Some(5 << 20)),
            (
                "a block past 128 KiB",
                zstd_frame(&[0x00, 0x60], &past),
                4 << 20,
                Some(2 << 20),
            ),
            (
                "the lists",
                zstd_frame(&[0x00, 0x38], &lists),
                128 << 10,
                Some(768 << 10),
            ),
            ("the tables", encoded, window, None),
        ] {
            let (decoded, peak) = peak_of(|| {
                let mut decoder = StreamingDecoder::new(frame.as_slice()).unwrap();
                std::io::copy(&mut decoder, &mut std::io::sink())
            });
            let bound = zstd_decoder(history, widen(frame.len()));
            #[expect(clippy::print_stderr, reason = "the peaks are the test's report")]
            {
                eprintln!("{name}: {decoded:?}, peak {peak} B, bound {bound} B");
            }
            assert_eq!(decoded.is_ok(), name == "the ring" || name == "the tables");
            assert!(peak <= bound, "{name}: {peak} B above {bound} B");
            if let Some(within) = within {
                assert!(bound - peak < within, "{name}: {peak} B, {bound} B");
            }
        }
    });
}

/// A build at the least its cut names holds no heap beyond its ledger: the plan of what
/// it counted (`everygraph_ingest::build::Cut::needs`, with the mapped rows kept where they
/// fit) is the least ledger in which each of its stages from the counting on holds no
/// more, and at that ledger the heap the build holds beyond what it reserved stays within
/// the [`UNRESERVED`] bytes of [`every_reservation_of_a_build_covers_its_heap`] in every
/// phase, while one byte less is refused at the cut. Where the build needs more before
/// its cut (the dictionary), the ledger is the
/// smallest from there that reaches the cut. Directed builds leave out the in-adjacency,
/// whose transposition makes a cut of its own.
#[test]
fn a_build_at_the_least_of_its_cut_holds_no_heap_beyond_its_ledger() {
    let _alone = alone();
    use everygraph_core::{InsufficientBudget, Memory, MemorySource, Pages};
    use everygraph_format::container::Provenance;
    use everygraph_ingest::build::{BuildOptions, Cut, GraphOptions, MappedRows, Progress, build};
    use everygraph_ingest::ids::KeyKind;
    use everygraph_ingest::text::{TextOptions, TextReader};

    /// The least ledger of the build at its cut, and whether that fits `ledger`.
    struct Least {
        ledger: u64,
        threads: usize,
        least: std::sync::OnceLock<u64>,
    }

    impl Progress for Least {
        fn checkpoint(&self, cut: &Cut<'_>) -> Result<MappedRows, InsufficientBudget> {
            let with = |ledger: u64, rows| {
                let needs = cut.needs(self.threads, ledger, rows);
                needs.stages[1..]
                    .iter()
                    .all(|s| s.needs.iter().map(|n| n.least).sum::<u64>() <= ledger)
            };
            let rows = |ledger| {
                [MappedRows::Keep, MappedRows::GiveBack]
                    .into_iter()
                    .find(|&rows| with(ledger, rows))
            };
            let (mut low, mut high) = (0_u64, 1_u64 << 40);
            while high - low > 1 {
                let mid = low + (high - low) / 2;
                if rows(mid).is_some() {
                    high = mid;
                } else {
                    low = mid;
                }
            }
            let _ = self.least.set(high);
            rows(self.ledger).ok_or(InsufficientBudget::new("ingest", high, self.ledger))
        }
    }

    const UNRESERVED: u64 = 32 << 10;
    if cfg!(miri) {
        return;
    }
    for (text_keys, directed, threads) in [(false, false, 1), (true, true, 4), (false, true, 2)] {
        let build_case = Build {
            text: text_keys,
            hubs: true,
            weight: false,
            time: false,
            directed,
            duplicates: everygraph_ingest::build::Duplicates::Events,
            threads,
            resident_items: u64::MAX,
            transpose_block: 1 << 18,
            cache_rows: true,
            chunk: 0,
        };
        let text = edge_list(&build_case);
        let pool = NonZeroUsize::new(threads).unwrap();
        let run = |ledger: Option<u64>| {
            counting::scope(pool, || {
                let reader =
                    TextReader::open(MemorySource::new(text.as_bytes()), &TextOptions::default())
                        .unwrap();
                let graph = GraphOptions {
                    directed,
                    ..GraphOptions::default()
                };
                let mut options = BuildOptions::new(graph, pool);
                options.in_adjacency = false;
                if text_keys {
                    options.ids = options.ids.with_kind(KeyKind::Bytes);
                }
                let budget = std::sync::Arc::new(ledger::Ledger::new(ledger, Pages::HEAP, None));
                let memory = Memory::from(budget);
                let least = Least {
                    ledger: ledger.unwrap_or(u64::MAX),
                    threads,
                    least: std::sync::OnceLock::new(),
                };
                let scratch = Files::new(
                    std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
                        .join(format!("heap-{}-cut", std::process::id())),
                );
                let sink = MemorySource::new(Vec::with_capacity(32 << 20));
                counting::start();
                let built = build(&reader, &options, &memory, &scratch, sink, &least)
                    .and_then(|u| u.commit(Provenance::default()));
                (
                    built.map(|_| ()).map_err(|e| e.to_string()),
                    counting::untracked_by_phase(),
                    least.least.get().copied(),
                )
            })
        };
        let (_, _, least) = run(None);
        let least = least.expect("the build reached its cut");
        // The smallest ledger from there that holds what the build holds before its cut.
        let mut ledger = least;
        let (done, phases) = loop {
            match run(Some(ledger)) {
                (done, phases, Some(_)) => break (done, phases),
                (_, _, None) => ledger += 1 << 16,
            }
        };
        assert!(
            done.is_ok(),
            "{text_keys} {directed} {threads}: not done at {ledger}, least {least}: {done:?}"
        );
        for (phase, beyond) in phases {
            assert!(
                beyond <= UNRESERVED,
                "{text_keys} {directed} {threads}: {beyond} B beyond the ledger in {phase}"
            );
        }
        if ledger == least {
            let (refused, _, _) = run(Some(least - 1));
            assert!(
                refused.is_err(),
                "{text_keys} {directed} {threads}: done below the least {least}"
            );
        }
    }
}
