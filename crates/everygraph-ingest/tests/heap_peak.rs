// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The heap a dictionary build uses, against the budget its accountant was given: the
//! peak of the bytes the program holds from the allocator, above what it held before
//! the build, must not exceed the budget. Spilled bytes go
//! to files, so they are not on the heap. And the heap of the text reader on zstd
//! frames that declare a large window (issue #191).
//!
//! This measures the heap as the program asks for it; the allocator's own retention on
//! top of it is in the reserve (`docs/ux-contract.md` P-21).
//!
//! Counting needs a global allocator, which needs `unsafe` (module `counting`,
//! CONTRIBUTING.md, "`unsafe`"). The cases here are small enough for CI; the large
//! sizes run with `cargo test --release -p everygraph-ingest --test heap_peak --
//! --ignored`.

#![cfg(unix)]

mod support;

use std::collections::BTreeMap;
use std::sync::Mutex;

use everygraph_core::Budget;
use everygraph_core::widen;
use everygraph_ingest::ids::{
    BuildOptions, ColumnType, Dictionary, IdOrder, Layout, build_dictionary,
};
use support::dictionary::{
    Files, Sealed, Synthetic, binary20, hex, short, sparse_int, splitmix, url,
};

mod counting {
    //! A global allocator that passes everything to `System` and counts the bytes in
    //! use and their peak. Safe code cannot replace the global allocator, hence the
    //! module's `unsafe` (CONTRIBUTING.md, "`unsafe`").
    #![allow(unsafe_code)]

    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static LIVE: AtomicUsize = AtomicUsize::new(0);
    static PEAK: AtomicUsize = AtomicUsize::new(0);

    /// Bytes in use now.
    pub fn live() -> usize {
        LIVE.load(Ordering::Relaxed)
    }

    /// Starts a new peak from the bytes in use now, and returns them.
    pub fn reset_peak() -> usize {
        let now = live();
        PEAK.store(now, Ordering::Relaxed);
        now
    }

    /// The largest number of bytes in use since [`reset_peak`].
    pub fn peak() -> usize {
        PEAK.load(Ordering::Relaxed)
    }

    fn grew(bytes: usize) {
        let now = LIVE.fetch_add(bytes, Ordering::Relaxed) + bytes;
        PEAK.fetch_max(now, Ordering::Relaxed);
    }

    pub struct Counting;

    // SAFETY: every block comes from `System` and goes back to it with the layout it
    // was allocated with; the counters do not touch the blocks.
    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            // SAFETY: the caller's contract for `alloc` is passed on unchanged.
            let p = unsafe { System.alloc(layout) };
            if !p.is_null() {
                grew(layout.size());
            }
            p
        }

        unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
            // SAFETY: as for `alloc`.
            let p = unsafe { System.alloc_zeroed(layout) };
            if !p.is_null() {
                grew(layout.size());
            }
            p
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
            // SAFETY: `ptr` was allocated by `System` with `layout` (every block of
            // this allocator is).
            unsafe { System.dealloc(ptr, layout) };
        }

        unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
            // The old and the new block may both exist while the data moves.
            grew(new_size);
            // SAFETY: `ptr` was allocated by `System` with `layout`, and the caller
            // guarantees `new_size` is valid for it.
            let p = unsafe { System.realloc(ptr, layout, new_size) };
            if p.is_null() {
                LIVE.fetch_sub(new_size, Ordering::Relaxed);
            } else {
                LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
            }
            p
        }
    }

    #[global_allocator]
    static GLOBAL: Counting = Counting;
}

/// Held while a test measures the peak: the tests of a binary share one allocator.
static MEASURING: Mutex<()> = Mutex::new(());

struct Case {
    name: &'static str,
    column: ColumnType,
    make: fn(u64, &mut Vec<u8>) -> Option<u64>,
    n: u64,
    budget: u64,
    order: IdOrder,
    layout: Layout,
}

/// Builds `case` and returns (heap peak above the start, ledger peak).
fn measure(case: &Case) -> (u64, u64) {
    let _measuring = MEASURING.lock().unwrap();
    let scratch = Files::new(std::env::temp_dir().join(format!(
        "everygraph-heap-{}-{}",
        std::process::id(),
        case.name
    )));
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
    let start = counting::reset_peak();
    let built = build_dictionary(&source, &options, &ledger, &scratch).unwrap();
    let heap = counting::peak() - start;
    assert!(!built.dictionary.is_empty());
    drop(built);
    drop(scratch);
    (u64::try_from(heap).unwrap(), ledger.peak())
}

fn check(cases: &[Case]) {
    // Threads exist before the first measurement (rayon's pool allocates once).
    everygraph_core::par::for_each_range(64, std::num::NonZeroUsize::MIN, |_| {});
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
    let utf8 = ColumnType::Utf8;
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
            column: ColumnType::FixedBinary { width: 20 },
            make: binary20,
            n: 500_000 * scale,
            budget: (16 << 20) * scale,
            order: IdOrder::Natural,
            layout: Layout::Split,
        },
        Case {
            name: "sparse-int",
            column: ColumnType::UInt { bits: 64 },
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
}

/// Large sizes: 15.5 M short keys under 256 MiB, and the others scaled alike.
#[test]
#[ignore = "minutes in a release build: cargo test --release -p everygraph-ingest --test heap_peak -- --ignored"]
fn the_heap_stays_within_the_budget_at_large_sizes() {
    check(&cases(16));
}

/// Opens the sections of `built` again with a fresh ledger, then builds the prefix
/// index alone: returns (the heap it allocated at its peak, what it reserved at its
/// peak). The keys are read from the scratch files, not from the heap.
fn prefix_index_peaks(built: &Dictionary<'_, Sealed>, prefix: &[u8], budget: u64) -> (u64, u64) {
    let sections: BTreeMap<&str, &Sealed> = built.sections().collect();
    let ledger = Budget::new(budget);
    let dict = Dictionary::open(&ledger, |name| sections.get(name).copied()).unwrap();
    let opened = ledger.used();
    assert_eq!(ledger.peak(), opened, "opening reserves only what it keeps");
    let start = counting::reset_peak();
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
/// much more: the key arena's old and new blocks while it grows, then what it keeps at
/// exact sizes.
#[test]
fn the_prefix_index_reserves_what_it_holds() {
    let _measuring = MEASURING.lock().unwrap();
    everygraph_core::par::for_each_range(64, std::num::NonZeroUsize::MIN, |_| {});
    let n = if cfg!(miri) { 300 } else { 300_000 };
    type Make = fn(u64, &mut Vec<u8>) -> Option<u64>;
    let kinds: [(&str, ColumnType, Make, &[u8]); 3] = [
        ("short", ColumnType::Utf8, short, b"u12"),
        (
            "url",
            ColumnType::Utf8,
            url,
            b"https://www.example-social-network.com/profiles/user-12",
        ),
        (
            "binary20",
            ColumnType::FixedBinary { width: 20 },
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
        let built = build_dictionary(&source, &BuildOptions::default(), &ledger, &scratch).unwrap();
        let (heap, reserved) = prefix_index_peaks(&built.dictionary, prefix, 1 << 30);
        #[expect(clippy::print_stderr, reason = "the ratio is the test's report")]
        {
            eprintln!(
                "{name}: prefix index heap peak {heap} B, reserved {reserved} B ({:.3})",
                reserved as f64 / heap as f64
            );
        }
        // Unreserved: the key being read and the result list, a few hundred bytes here.
        assert!(
            heap <= reserved + (4 << 10),
            "{name}: heap {heap} above its reservation {reserved}"
        );
        assert!(
            reserved <= heap + heap / 4,
            "{name}: reserved {reserved} for a heap of {heap}"
        );
    }
}

/// More text keys than one 1 GiB allocation of 16-byte spans holds (2^26), built and
/// searched by prefix within one 4 GiB budget, and the prefix index alone within its
/// reservation. Before the segment rule, the prefix index refused them.
#[test]
#[ignore = "minutes, about 5 GB and 8 GB of scratch: cargo test --release -p everygraph-ingest --test heap_peak -- --ignored above_2_26"]
fn a_dictionary_above_2_26_keys_builds_and_searches_by_prefix() {
    let _measuring = MEASURING.lock().unwrap();
    everygraph_core::par::for_each_range(64, std::num::NonZeroUsize::MIN, |_| {});
    let scratch = Files::new(
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("heap-{}-above-2-26", std::process::id())),
    );
    let budget = 4_u64 << 30;
    let ledger = Budget::new(budget);
    let n = 96_000_000;
    let source = Synthetic {
        column: ColumnType::Utf8,
        n,
        stream: 2 * n,
        make: short,
    };
    let start = counting::reset_peak();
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
}

/// A zstd frame (RFC 8878 § 3.1.1) holding `text` in one raw block, with a window
/// descriptor of 128 MiB (`0x88`: exponent 17, mantissa 0), the most `ruzstd` accepts.
fn frame_with_a_large_window(text: &[u8]) -> Vec<u8> {
    let mut frame = vec![0x28, 0xb5, 0x2f, 0xfd, 0x00, 0x88];
    let header = 1 | (u32::try_from(text.len()).unwrap() << 3);
    frame.extend_from_slice(&header.to_le_bytes()[..3]);
    frame.extend_from_slice(text);
    frame
}

/// Bytes the heap gained at its peak while `f` ran.
fn peak_of(f: impl FnOnce()) -> usize {
    let start = counting::reset_peak();
    f();
    counting::peak() - start
}

/// `ruzstd` 0.9.1 reserves a frame's declared window when a decoder is reused for
/// another frame (`DecodeBuffer::reset`), not when a decoder is new: a reader that
/// reused decoders would request up to 128 MiB per frame decoded at once, outside the
/// ledger (issue #191). The reader makes a decoder per frame; this fails if it reuses
/// one.
#[test]
fn zstd_frames_that_declare_a_large_window_do_not_get_it() {
    use std::io::Read;

    use everygraph_core::MemorySource;
    use everygraph_ingest::text::{TextOptions, TextReader};
    use ruzstd::decoding::{FrameDecoder, StreamingDecoder};

    if cfg!(miri) {
        return;
    }
    let _measuring = MEASURING.lock().unwrap();
    let one = frame_with_a_large_window(b"1 2\n");
    // What ruzstd does, pinned: if this changes, the reasoning above is to be redone.
    let fresh = peak_of(|| {
        let mut text = Vec::new();
        StreamingDecoder::new(one.as_slice())
            .unwrap()
            .read_to_end(&mut text)
            .unwrap();
        assert_eq!(text, b"1 2\n");
    });
    let reused = peak_of(|| {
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
    let reader = peak_of(|| {
        let text = TextReader::open(MemorySource::new(frames), &TextOptions::default()).unwrap();
        rows = text.read(|batch| batch.len()).unwrap().summary.rows;
    });
    assert_eq!(rows, 64);
    assert!(reader < 16 << 20, "the reader took {reader} bytes");
}

/// The statistics of an adjacency (`docs/spec/eg-adjacency.md` § 3.3), counted as the
/// build counts them in the pass that writes the index: the heap they add stays within
/// what the build reserves for them, `STATS_HEAP_BYTES`, whatever the node count.
#[test]
fn the_statistics_add_at_most_their_reservation() {
    // Miri checks the counting allocator in `the_heap_stays_within_the_budget`.
    if cfg!(miri) {
        return;
    }
    use everygraph_core::Memory;
    use everygraph_format::adjacency::{
        AdjacencyStats, InLists, IndexBuilder, ListCounts, STATS_HEAP_BYTES,
    };

    everygraph_core::par::for_each_range(64, std::num::NonZeroUsize::MIN, |_| {});
    for nodes in [1_000_u32, 70_000, 3_000_000] {
        let _measuring = MEASURING.lock().unwrap();
        let mut index = IndexBuilder::new(&Memory::unlimited(), nodes).unwrap();
        let mut lists = ListCounts::default();
        for v in 0..nodes {
            let d = v % 7;
            index.push(d, u64::from(d.div_ceil(4) + d)).unwrap();
            lists.add_list(v, 0..d);
        }
        let start = counting::reset_peak();
        let in_lists = InLists {
            data_bytes: index.data_bytes(),
            max_degree: 6,
        };
        let bytes = AdjacencyStats::new(index.profile(), lists)
            .with_in_lists(in_lists)
            .to_bytes(&[0; 32]);
        let heap = counting::peak() - start;
        assert_eq!(bytes.len(), AdjacencyStats::section_bytes(nodes));
        #[expect(clippy::print_stderr, reason = "the peak is the test's report")]
        {
            eprintln!("statistics of {nodes} nodes: heap peak {heap} B");
        }
        assert!(
            heap <= STATS_HEAP_BYTES,
            "{nodes} nodes: {heap} bytes above {STATS_HEAP_BYTES}"
        );
    }
}

/// The heap of whole builds, against their budget: a directed and an undirected random
/// graph, built in memory. Printed, so that two revisions of the build can be compared
/// (the peak change of the `.stats` sections, #422).
#[test]
fn the_heap_of_a_build_stays_within_its_budget() {
    // Miri checks the counting allocator in `the_heap_stays_within_the_budget`.
    if cfg!(miri) {
        return;
    }
    use everygraph_core::{Memory, MemorySource};
    use everygraph_format::container::Provenance;
    use everygraph_ingest::build::{BuildOptions, GraphOptions, Silent, build};
    use everygraph_ingest::ids::MemoryScratch;
    use everygraph_ingest::text::{TextOptions, TextReader};

    let _measuring = MEASURING.lock().unwrap();
    everygraph_core::par::for_each_range(64, std::num::NonZeroUsize::MIN, |_| {});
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
        let options = BuildOptions::new(graph, std::num::NonZeroUsize::new(4).unwrap());
        let start = counting::reset_peak();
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
            widen(heap) <= budget,
            "heap {heap} above the budget {budget}"
        );
    }
}

/// Parquet files whose headers declare sizes far above their length (issue #33): the
/// reader refuses them before it allocates anything of the declared size.
#[test]
fn parquet_sizes_a_file_declares_are_not_allocated() {
    use everygraph_core::{Memory, MemorySource};
    use everygraph_ingest::parquet::{ParquetError, ParquetOptions, ParquetReader};
    use everygraph_ingest::text::Column;
    use support::parquet::Crafted;

    if cfg!(miri) {
        return;
    }
    let _measuring = MEASURING.lock().unwrap();
    everygraph_core::par::for_each_range(64, std::num::NonZeroUsize::MIN, |_| {});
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
        source: Some(Column::Index(0)),
        target: Some(Column::Index(0)),
        ..ParquetOptions::default()
    };
    for crafted in hostile {
        let bytes = crafted.bytes();
        let mut result = None;
        let peak = peak_of(|| {
            let opened =
                ParquetReader::open(MemorySource::new(bytes), &options, &Memory::unlimited());
            result = Some(matches!(opened, Err(ParquetError::InvalidInput(_))));
        });
        assert_eq!(result, Some(true), "{crafted:?}");
        // Each declares 2 GiB or more; threads of the pool that first take part hold a
        // little.
        assert!(peak < 1 << 20, "{crafted:?}: {peak} bytes");
    }
}

/// The heap of Parquet reads against their ledger: what the reader holds beyond what it
/// reserved stays below a few kilobytes (the parallel facade's vectors), for tables of
/// strings and numbers, in every codec and both page versions, and for the files of
/// production writers (`tests/parquet/`).
#[test]
fn the_heap_of_a_parquet_read_stays_within_its_ledger() {
    use std::path::Path;

    use everygraph_core::{Memory, MemorySource};
    use everygraph_ingest::parquet::{ParquetOptions, ParquetReader};
    use everygraph_ingest::text::{Batch, Column, OnInvalid};
    use parquet::basic::Compression;
    use support::parquet::{Ids, Table, TimeType, Writing, gzip};

    if cfg!(miri) {
        return;
    }
    let _measuring = MEASURING.lock().unwrap();
    everygraph_core::par::for_each_range(64, std::num::NonZeroUsize::MIN, |_| {});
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
            };
            let options = ParquetOptions {
                weight: table.weight.as_ref().map(|_| Column::from("w")),
                time: table.time.as_ref().map(|_| Column::from("t")),
                kind: table.kind.as_ref().map(|_| Column::from("k")),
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
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parquet");
    for name in [
        "duckdb-zstd.parquet",
        "polars-zstd.parquet",
        "pyarrow-zstd-v2.parquet",
        "duckdb-strings-v2.parquet",
    ] {
        let options = ParquetOptions {
            source: Some(Column::from("src")),
            target: Some(Column::from("dst")),
            weight: Some(Column::from("w")),
            time: Some(Column::from("t")),
            kind: Some(Column::from("name")),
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
        let ledger = std::sync::Arc::new(Budget::new(1 << 30));
        let memory = Memory::from(ledger.clone());
        let source = MemorySource::new(bytes);
        let start = counting::reset_peak();
        let reader = ParquetReader::open(source, &options, &memory).unwrap();
        let rows = reader.read(&memory, Batch::len).unwrap().summary.rows;
        let heap = widen(counting::peak() - start);
        // The file itself is not the reader's, nor are the counts `read` returns.
        let file = reader.layout().rows;
        #[expect(clippy::print_stderr, reason = "the peaks are the test's report")]
        {
            eprintln!(
                "{name}: {rows} rows, heap peak {heap} B, ledger peak {} B",
                ledger.peak()
            );
        }
        assert!(rows > 0 && file > 0);
        assert!(
            heap <= ledger.peak() + (16 << 10),
            "{name}: heap {heap} above the ledger's {}",
            ledger.peak()
        );
        drop(reader);
        assert_eq!(ledger.used(), 0, "{name}");
    }
}
