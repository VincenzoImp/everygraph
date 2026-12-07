// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The `.stats` section of an adjacency (`docs/spec/eg-adjacency.md` § 3.3) against a
//! naive count of the lists, on the oracle corpus and on generated CSRs: the counts of
//! the index ([`DegreeProfile::of`]) and of the streaming encoder
//! ([`IndexBuilder::profile`]) agree with it, the in-lists' size
//! ([`InListsCounter`]) is that of the encoded transpose, the section reads back to what
//! was written in both versions, and bytes that break a rule are refused.

#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    reason = "test graphs have fewer than 2^31 nodes and entries"
)]

use crate::support;

use std::collections::BTreeSet;

use everygraph_core::Memory;
use everygraph_format::adjacency::{
    AdjacencyIndex, AdjacencyStats, DEGREE_BUCKETS, DegreeProfile, FormatError, InLists,
    InListsCounter, IndexBuilder, LINE_SHIFT, ListCounts, MAX_RANGES, MAX_SECTION_BYTES,
    append_record, encode,
};
use everygraph_oracle::corpus::{Tier, specs};
use everygraph_oracle::generators::generate;
use everygraph_oracle::projection::Projection;
use proptest::prelude::*;
use support::{MIRI, config, csr};

/// The counts of § 3.3, from the lists, written without the crate's code.
#[derive(Debug, PartialEq, Eq)]
struct Naive {
    max_degree: u32,
    lists: Vec<u64>,
    bucket_entries: Vec<u64>,
    hubs: u64,
    hub_lines: u64,
    range_nodes: u64,
    ranges: Vec<u64>,
    loops: u64,
    gap_bits: u64,
}

fn naive(lists: &[Vec<u32>]) -> Naive {
    let n = lists.len() as u64;
    let entries: u64 = lists.iter().map(|l| l.len() as u64).sum();
    let mut out = Naive {
        max_degree: 0,
        lists: vec![0; 33],
        bucket_entries: vec![0; 33],
        hubs: 0,
        hub_lines: 0,
        range_nodes: 1,
        ranges: Vec::new(),
        loops: 0,
        gap_bits: 0,
    };
    while n.div_ceil(out.range_nodes) > 1024 {
        out.range_nodes *= 2;
    }
    out.ranges = vec![0; n.div_ceil(out.range_nodes) as usize];
    let mut lines = BTreeSet::new();
    for (v, list) in lists.iter().enumerate() {
        let d = list.len() as u64;
        // The bucket: the k with 2^(k−1) ≤ d < 2^k, by search.
        let k = (0..33).find(|&k| d < 1 << k).unwrap();
        out.lists[k] += 1;
        out.bucket_entries[k] += d;
        out.max_degree = out.max_degree.max(d as u32);
        if (d as f64) > entries as f64 / n as f64 {
            out.hubs += 1;
            lines.insert(v / 16);
        }
        out.ranges[(v as u64 / out.range_nodes) as usize] += d;
        let mut previous = v as i64;
        for (j, &t) in list.iter().enumerate() {
            let gap = if j == 0 {
                (i64::from(t) - previous).abs()
            } else {
                i64::from(t) - previous
            };
            // Binary digits of the gap.
            out.gap_bits += format!("{gap:b}").trim_start_matches('0').len() as u64;
            out.loops += u64::from(t as usize == v);
            previous = i64::from(t);
        }
    }
    out.hub_lines = lines.len() as u64;
    out
}

/// A binding of the sections a record was counted from; any value serves here.
const BOUND: [u8; 32] = [7; 32];

/// The size of the in-lists of `lists`, counted entry by entry.
fn counted_in_lists(lists: &[Vec<u32>]) -> InLists {
    let mut counter = InListsCounter::new(&Memory::unlimited(), lists.len() as u32).unwrap();
    for (v, list) in lists.iter().enumerate() {
        for &t in list {
            counter.add(v as u32, t);
        }
    }
    counter.finish()
}

/// The size of the in-lists of `lists`: their transpose, encoded.
fn naive_in_lists(lists: &[Vec<u32>]) -> InLists {
    let mut transpose = vec![Vec::new(); lists.len()];
    for (v, list) in lists.iter().enumerate() {
        for &t in list {
            transpose[t as usize].push(v as u32);
        }
    }
    let (offsets, targets) = csr(&transpose);
    InLists {
        data_bytes: encode(&offsets, &targets).unwrap().data.len() as u64,
        max_degree: transpose.iter().map(Vec::len).max().unwrap_or(0) as u32,
    }
}

/// The statistics as a writer computes them: the profile of the streaming encoder, the
/// list counts list by list, and the in-lists.
fn written(lists: &[Vec<u32>]) -> AdjacencyStats {
    let mut builder = IndexBuilder::new(&Memory::unlimited(), lists.len() as u32).unwrap();
    let mut counts = ListCounts::default();
    let mut record = Vec::new();
    for (v, list) in lists.iter().enumerate() {
        record.clear();
        let d = append_record(v as u32, list.iter().copied(), &mut record).unwrap();
        builder.push(d, record.len() as u64).unwrap();
        counts.add_list(v as u32, list.iter().copied());
    }
    assert_eq!(
        builder.entries(),
        lists.iter().map(Vec::len).sum::<usize>() as u64
    );
    AdjacencyStats::new(builder.profile(), counts).with_in_lists(counted_in_lists(lists))
}

/// Every count against the naive one, the index's profile against the encoder's, and
/// the section's bytes read back.
fn check(lists: &[Vec<u32>]) {
    let (offsets, targets) = csr(lists);
    let encoded = encode(&offsets, &targets).unwrap();
    let index = AdjacencyIndex::parse(&encoded.index).unwrap();
    let stats = written(lists);
    let d = stats.degrees();
    assert_eq!(&DegreeProfile::of(&index), d, "the index and the encoder");
    let got = Naive {
        max_degree: d.max_degree(),
        lists: d.bucket_lists().to_vec(),
        bucket_entries: d.bucket_entries().to_vec(),
        hubs: d.hubs(),
        hub_lines: d.hub_lines(),
        range_nodes: d.range_nodes(),
        ranges: d.range_entries().to_vec(),
        loops: stats.lists().loops,
        gap_bits: stats.lists().gap_bits,
    };
    assert_eq!(got, naive(lists));
    assert_eq!((d.nodes(), d.entries()), (index.nodes(), index.entries()));
    for power in 0..32 {
        let (lists_above, entries_above) = lists
            .iter()
            .filter(|l| l.len() as u64 >= 1 << power)
            .fold((0, 0), |(c, e), l| (c + 1, e + l.len() as u64));
        assert_eq!(d.at_least(power), (lists_above, entries_above));
    }
    assert_eq!(stats.in_lists(), Some(naive_in_lists(lists)));
    let bytes = stats.to_bytes(&BOUND);
    assert_eq!(bytes.len(), AdjacencyStats::section_bytes(index.nodes()));
    assert!(bytes.len() <= MAX_SECTION_BYTES);
    let (degrees, counts, _) = stats.clone().into_parts();
    assert_eq!(
        AdjacencyStats::parse(&bytes, &index, &BOUND),
        Ok(Some(stats))
    );
    // A version-1 record, as files written before version 2 hold: the in-lists unknown.
    let older = AdjacencyStats::new(degrees, counts);
    let bytes = older.to_bytes(&BOUND);
    assert_eq!(
        bytes.len() + 16,
        AdjacencyStats::section_bytes(index.nodes())
    );
    let read = AdjacencyStats::parse(&bytes, &index, &BOUND)
        .unwrap()
        .unwrap();
    assert_eq!((read.in_lists(), read), (None, older));
}

#[test]
fn the_oracle_corpus_counts_as_the_naive_count() {
    let step = if MIRI { 40 } else { 1 };
    let mut checked = 0;
    for spec in specs(Tier::Ci).iter().step_by(step) {
        let g = generate(spec);
        if MIRI && g.n > 300 {
            continue;
        }
        let p = Projection::new(&g);
        for adj in [&p.out, &p.inn] {
            let mut lists: Vec<Vec<u32>> = (0..adj.n()).map(|v| adj.list(v).to_vec()).collect();
            for (v, l) in lists.iter_mut().enumerate() {
                if p.kept_loops(v) > 0 {
                    let at = l.partition_point(|&u| (u as usize) < v);
                    l.insert(at, v as u32);
                }
            }
            check(&lists);
        }
        checked += 1;
    }
    assert!(checked >= if MIRI { 3 } else { 140 }, "{checked} graphs");
}

/// Lists of random lengths, a few of them hubs, over up to `n` nodes, loops included.
fn lists_strategy() -> impl Strategy<Value = Vec<Vec<u32>>> {
    (0usize..3000).prop_flat_map(|n| {
        let list = prop_oneof![
            8 => prop::collection::btree_set(0..n.max(1) as u32, 0..4),
            1 => prop::collection::btree_set(0..n.max(1) as u32, 0..300),
        ];
        prop::collection::vec(list.prop_map(|s| s.into_iter().collect()), n)
    })
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn generated_lists_count_as_the_naive_count(lists in lists_strategy()) {
        check(&lists);
    }
}

/// Ranges: a range count up to 1,024, one past it doubling the range, and lines around
/// their boundaries. Only the index is built, from degrees.
#[test]
fn ranges_and_lines_on_their_boundaries() {
    for n in [0_u32, 1, 15, 16, 17, 1024, 1025, 2048, 2049, 70_000] {
        let lists: Vec<Vec<u32>> = (0..n)
            .map(|v| {
                if v % 37 == 0 {
                    (0..40.min(n)).collect()
                } else {
                    vec![v]
                }
            })
            .collect();
        check(&lists);
        let index_ranges = written(&lists).degrees().range_entries().len() as u32;
        assert!(index_ranges <= MAX_RANGES);
        assert_eq!(
            index_ranges,
            n.div_ceil(written(&lists).degrees().range_nodes() as u32)
        );
    }
    assert_eq!(1 << LINE_SHIFT, 16);
    assert_eq!(DEGREE_BUCKETS, 33);
}

/// Bytes that break a rule of § 5 are refused: the magic, a version-1 record cut
/// short, and counts that do not add up or do not fit one another.
#[test]
fn bytes_that_break_a_rule_are_refused() {
    let (index, good) = forty();
    let parse = |b: &[u8]| AdjacencyStats::parse(b, &index, &BOUND);
    let set = |at: usize, value: u64, width: usize| {
        let mut b = good.clone();
        b[at..at + width].copy_from_slice(&value.to_le_bytes()[..width]);
        b
    };
    assert!(matches!(parse(&good), Ok(Some(_))));
    assert_eq!(parse(&good[..15]), Err(FormatError::Truncated));
    assert_eq!(parse(&set(0, 0, 1)), Err(FormatError::BadMagic));
    assert!(matches!(
        parse(&good[..good.len() - 8]),
        Err(FormatError::Length { .. })
    ));
    // A count tied to others by a sum, one larger: the nodes, the entries, each bucket
    // and each range.
    let word = |at: usize| u64::from_le_bytes(good[at..at + 8].try_into().unwrap());
    let in_at = good.len() - 16;
    for at in [48, 56].into_iter().chain((112..in_at).step_by(8)) {
        let damaged = parse(&set(at, word(at) + 1, 8));
        assert!(
            matches!(damaged, Err(FormatError::Invalid(_))),
            "word at {at}: {damaged:?}"
        );
    }
    // The counts checked by their shape: a longest list in another bucket or one that
    // its bucket's entries do not fit, more loops or gap bits than the entries allow,
    // fewer gap bits than the entries that are not loops, more hubs than nodes, hub
    // lines too few.
    let entries = word(56);
    for (at, value) in [
        (64, 1 << 31),
        (64, 1 << 32),
        (64, word(64) + 1),
        (72, entries + 1),
        (80, 32 * entries + 1),
        (80, entries - word(72) - 1),
        (88, 41),
        (96, 0),
        (in_at, 0),
        (in_at, 41),
        (in_at, 1 << 32),
        (in_at, entries.div_ceil(40) - 1),
        (in_at + 8, entries + entries.div_ceil(4) - 1),
        (in_at + 8, 4 * entries + (entries + 3 * 40) / 4 + 1),
    ] {
        let damaged = parse(&set(at, value, 8));
        assert!(
            matches!(damaged, Err(FormatError::Invalid(_))),
            "{value} at {at}: {damaged:?}"
        );
    }
    // Loops, gap bits and the in-lists within those bounds: only the lists tell
    // (`verify`).
    assert!(matches!(parse(&set(72, word(72) + 1, 8)), Ok(Some(_))));
    assert!(matches!(parse(&set(80, word(80) + 1, 8)), Ok(Some(_))));
    assert!(matches!(parse(&set(in_at, 40, 8)), Ok(Some(_))));
    let most = 4 * entries + (entries + 3 * entries.min(40)) / 4;
    assert!(matches!(parse(&set(in_at + 8, most, 8)), Ok(Some(_))));
    let least = entries + entries.div_ceil(4);
    assert!(matches!(parse(&set(in_at + 8, least, 8)), Ok(Some(_))));
    assert!(matches!(
        parse(&set(in_at + 8, word(in_at + 8) + 1, 8)),
        Ok(Some(_))
    ));
    assert!(matches!(
        parse(&set(104, 1, 4)),
        Err(FormatError::Invalid(_))
    ));
    assert!(matches!(
        parse(&set(108, 1, 4)),
        Err(FormatError::Invalid(_))
    ));
}

/// A graph of 40 nodes, its index and its record.
fn forty() -> (AdjacencyIndex, Vec<u8>) {
    let lists: Vec<Vec<u32>> = (0..40u32)
        .map(|v| (0..(v % 9)).map(|j| (v + j) % 40).collect::<BTreeSet<_>>())
        .map(|s| s.into_iter().collect())
        .collect();
    let (offsets, targets) = csr(&lists);
    let index = AdjacencyIndex::parse(&encode(&offsets, &targets).unwrap().index).unwrap();
    (index, written(&lists).to_bytes(&BOUND))
}

/// What a reader ignores, as if the section were absent: a record of a later version
/// or with flags, one longer than its version gives (later counts appended), and one
/// counted from other sections.
#[test]
fn records_a_reader_cannot_use_read_as_absent() {
    let (index, good) = forty();
    let parse = |b: &[u8], bound: &[u8; 32]| AdjacencyStats::parse(b, &index, bound);
    let mut newer = good.clone();
    newer[8] = 3;
    newer.resize(9000, 0xAB);
    assert_eq!(parse(&newer, &BOUND), Ok(None));
    let mut flagged = good.clone();
    flagged[12] = 1;
    assert_eq!(parse(&flagged, &BOUND), Ok(None));
    let mut longer = good.clone();
    longer.extend_from_slice(&[0xCD; 16]);
    assert_eq!(parse(&longer, &BOUND), Ok(None));
    assert_eq!(parse(&good, &[8; 32]), Ok(None));
}

/// The longest `.stats` section is that of a graph with the most ranges: 2^32 − 1
/// nodes.
#[test]
fn the_longest_section_is_that_of_the_most_ranges() {
    assert_eq!(AdjacencyStats::section_bytes(u32::MAX), MAX_SECTION_BYTES);
    assert!((0..20).all(|k| AdjacencyStats::section_bytes(1 << k) <= MAX_SECTION_BYTES));
}
