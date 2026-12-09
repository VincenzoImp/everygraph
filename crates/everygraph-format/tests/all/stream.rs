// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The list-by-list encoder writes the bytes of `encode`, each record as long as
//! `record_bytes` says, and the `.events` section round-trips and is refused when
//! damaged (`docs/spec/eg-adjacency.md` § 3.1, § 5).

#![forbid(unsafe_code)]

use crate::support;

use everygraph_core::{Budget, Memory};
use everygraph_format::adjacency::{
    AdjacencyEvents, AdjacencyIndex, EncodeError, FormatError, IndexBuilder, append_record, encode,
    encode_events, events_section_bytes, record_bound, record_bytes,
};
use proptest::prelude::*;
use support::{MIRI, config, csr};

fn arb_lists() -> impl Strategy<Value = Vec<Vec<u32>>> {
    let target = prop_oneof![0u32..64, any::<u32>(), (u32::MAX - 64)..=u32::MAX];
    let (lists, longest) = if MIRI { (6, 12) } else { (40, 90) };
    proptest::collection::vec(
        proptest::collection::btree_set(target, 0..longest)
            .prop_map(|s| s.into_iter().collect::<Vec<_>>()),
        0..lists,
    )
}

/// The data and index the list-by-list encoder writes.
fn stream(lists: &[Vec<u32>], events: bool) -> (Vec<u8>, Vec<u8>) {
    let memory = Memory::unlimited();
    let nodes = u32::try_from(lists.len()).unwrap();
    let mut index = IndexBuilder::new(&memory, nodes).unwrap();
    let mut data = Vec::new();
    for (v, list) in lists.iter().enumerate() {
        let before = data.len();
        let degree = append_record(u32::try_from(v).unwrap(), list.iter().copied(), &mut data);
        let record = (data.len() - before) as u64;
        assert!(record <= record_bound(list.len() as u64));
        assert_eq!(record_bytes(u32::try_from(v).unwrap(), list), Some(record));
        index.push(degree.unwrap(), record).unwrap();
    }
    (data, index.finish(events).unwrap().to_vec())
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn list_by_list_is_byte_identical_to_encode(lists in arb_lists()) {
        let (offsets, targets) = csr(&lists);
        let whole = encode(&offsets, &targets).unwrap();
        let (data, index) = stream(&lists, false);
        prop_assert_eq!(&data, &whole.data);
        prop_assert_eq!(&index, &whole.index);
    }

    #[test]
    fn events_round_trip(
        multiplicities in proptest::collection::vec(1u64..5, 1..300),
        extra in any::<prop::sample::Index>(),
    ) {
        let mut multiplicities = multiplicities;
        let at = extra.index(multiplicities.len());
        multiplicities[at] += 1;
        let entries = multiplicities.len() as u64;
        let events: u64 = multiplicities.iter().sum();
        let section = encode_events(entries, events, multiplicities.iter().copied()).unwrap();
        prop_assert_eq!(section.len() as u64, events_section_bytes(entries, events).unwrap());
        let index = one_list_index(entries, true);
        let parsed = AdjacencyEvents::parse(&section, &index).unwrap();
        prop_assert_eq!(parsed.events(), events);
        prop_assert_eq!(parsed.entries(), entries);
        prop_assert_eq!(parsed.multiplicities().unwrap().collect::<Vec<_>>(), multiplicities.clone());
        let mut start = 0;
        for (e, &m) in multiplicities.iter().enumerate() {
            prop_assert_eq!(parsed.event_range(e as u64).unwrap(), start..start + m);
            start += m;
        }
    }
}

/// The index of one node listing `0..entries`, with or without flag bit 1.
fn one_list_index(entries: u64, events: bool) -> AdjacencyIndex {
    let list: Vec<u32> = (0..u32::try_from(entries).unwrap()).collect();
    let (_, index) = stream(&[list], events);
    AdjacencyIndex::parse(&index).unwrap()
}

#[test]
fn the_events_flag_is_the_only_difference_in_the_index() {
    let lists = vec![vec![1, 2], vec![], vec![0, 5, 9]];
    let (_, plain) = stream(&lists, false);
    let (_, flagged) = stream(&lists, true);
    assert_eq!(plain.len(), flagged.len());
    let differ: Vec<usize> = (0..plain.len())
        .filter(|&i| plain[i] != flagged[i])
        .collect();
    assert_eq!(differ, vec![12]);
    assert_eq!(flagged[12], 2);
    assert!(AdjacencyIndex::parse(&flagged).unwrap().has_events());
    assert!(!AdjacencyIndex::parse(&plain).unwrap().has_events());
}

#[test]
fn the_index_builder_refuses_what_encode_refuses() {
    let memory = Memory::unlimited();
    let mut index = IndexBuilder::new(&memory, 1).unwrap();
    assert!(matches!(index.push(2, 1), Err(EncodeError::Offsets(_))));
    assert!(matches!(index.push(0, 1), Err(EncodeError::Offsets(_))));
    index.push(1, 2).unwrap();
    assert!(matches!(index.push(1, 2), Err(EncodeError::Offsets(_))));
    let short = IndexBuilder::new(&memory, 2).unwrap();
    assert!(matches!(short.finish(false), Err(EncodeError::Offsets(_))));
    // Offsets from 0 to the targets' length that decrease on the way.
    assert!(matches!(
        encode(&[0, 2, 1, 2], &[1, 2]),
        Err(EncodeError::Offsets(_))
    ));
    let mut data = Vec::new();
    assert_eq!(
        append_record(3, [4, 4], &mut data),
        Err(EncodeError::NotIncreasing { node: 3 })
    );
    assert!(data.is_empty());
    assert_eq!(record_bytes(3, &[4, 4]), None);
}

#[test]
fn the_index_builder_reserves_its_memory() {
    let budget = std::sync::Arc::new(Budget::new(1000));
    let memory = Memory::from(std::sync::Arc::clone(&budget));
    assert!(IndexBuilder::new(&memory, 100).is_err());
    let index = IndexBuilder::new(&memory, 10).unwrap();
    assert_eq!(budget.used(), 120);
    drop(index);
    assert_eq!(budget.used(), 0);
}

#[test]
fn encode_events_refuses_bad_multiplicities() {
    let bad = |entries, events, m: &[u64]| {
        assert!(
            matches!(
                encode_events(entries, events, m.iter().copied()),
                Err(EncodeError::Offsets(_))
            ),
            "{m:?}"
        );
    };
    bad(2, 2, &[1, 1]);
    bad(2, 3, &[1, 1]);
    bad(2, 3, &[3, 0]);
    bad(2, 3, &[1, 2, 1]);
    bad(2, 4, &[1, 2]);
    bad(3, 5, &[2, 3]);
    assert!(encode_events(2, 3, [1, 2]).is_ok());
}

/// On a 32-bit target, a sequence with a part of more bits than a `usize` counts is not
/// encoded: 2^31 offsets up to 2^31 + 64 have a high part of 2^32 + 64 bits. The sizing
/// rules give its size, as on every target, and `encode_events` refuses with it before it
/// reads a multiplicity; so it does for more entries than a `usize` counts. On a 64-bit
/// target the same counts are a section of 512 MiB.
#[cfg(target_pointer_width = "32")]
#[test]
fn a_sequence_too_long_for_the_target_is_not_encoded() {
    use everygraph_format::adjacency::index_bytes_bound;

    let (entries, events) = ((1_u64 << 31) - 1, (1_u64 << 31) + 64);
    let section = (1 << 29) + 8 + 32;
    assert_eq!(events_section_bytes(entries, events), Some(section));
    assert!(index_bytes_bound(entries, 0, events).is_some_and(|b| b > 2 * section));
    for (entries, events, bytes) in [
        (entries, events, section),
        (1 << 32, (1 << 32) + 1, (1 << 30) + 8 + 32),
    ] {
        assert_eq!(
            encode_events(entries, events, std::iter::empty()),
            Err(EncodeError::OutOfMemory { bytes })
        );
    }
}

/// `section` with `value` written at byte `at`.
fn with_header(section: &[u8], at: usize, value: &[u8]) -> Vec<u8> {
    let mut s = section.to_vec();
    s[at..at + value.len()].copy_from_slice(value);
    s
}

/// An `.events` section that breaks a rule of its header or does not fit its index is
/// refused when it is opened, for its reason. Huge counts never wrap: the length is
/// computed with checked arithmetic.
#[test]
fn hostile_events_sections_are_refused_at_open() {
    type Matches = fn(&FormatError) -> bool;
    let section = encode_events(3, 5, [1, 3, 1]).unwrap();
    let index = || one_list_index(3, true);
    assert!(AdjacencyEvents::parse(&section, &index()).is_ok());
    let length: Matches = |e| matches!(e, FormatError::Length { .. });
    let events = |n: u64| with_header(&section, 24, &n.to_le_bytes());
    let mut longer = section.clone();
    longer.extend_from_slice(&[0; 8]);
    let cases: [(Vec<u8>, AdjacencyIndex, Matches); 11] = [
        (section[..31].to_vec(), index(), |e| {
            *e == FormatError::Truncated
        }),
        (with_header(&section, 0, b"X"), index(), |e| {
            *e == FormatError::BadMagic
        }),
        (
            with_header(&section, 8, &2u32.to_le_bytes()),
            index(),
            |e| *e == FormatError::UnsupportedVersion(2),
        ),
        (
            with_header(&section, 12, &1u32.to_le_bytes()),
            index(),
            |e| *e == FormatError::UnsupportedFlags(1),
        ),
        (section.clone(), one_list_index(3, false), |e| {
            *e == FormatError::Invalid("a .events section for an index without flag bit 1")
        }),
        (section.clone(), one_list_index(4, true), |e| {
            *e == FormatError::Invalid(".events entries differ from the index")
        }),
        (events(3), index(), |e| {
            *e == FormatError::Invalid("a .events section with no repeated pair")
        }),
        (events(u64::MAX), index(), length),
        (events(u64::MAX / 3), index(), length),
        (events(1 << 40), index(), length),
        (longer, index(), length),
    ];
    for (i, (bytes, index, matches)) in cases.into_iter().enumerate() {
        let e = AdjacencyEvents::parse(&bytes, &index).expect_err("must be refused");
        assert!(matches(&e), "case {i}: {e:?}");
    }
}

/// Every bit of the sequence flipped: the parse refuses it at first use, or reads
/// another valid sequence. A sequence of large gaps has low bits, whose flips move an
/// offset by less than a gap, to before the first or onto its neighbour.
#[test]
fn a_damaged_sequence_is_refused_at_first_use() {
    for (events, multiplicities) in [(5, [1, 3, 1]), (40, [1, 30, 9])] {
        let section = encode_events(3, events, multiplicities).unwrap();
        let index = one_list_index(3, true);
        let mut refused = 0;
        for bit in 32 * 8..section.len() * 8 {
            let mut damaged = section.clone();
            damaged[bit / 8] ^= 1 << (bit % 8);
            let parsed = AdjacencyEvents::parse(&damaged, &index).unwrap();
            match parsed.check() {
                Err(_) => {
                    refused += 1;
                    assert!(parsed.event_range(0).is_err());
                    assert!(parsed.multiplicities().is_err());
                }
                // Another valid sequence: it still ends at `events` and increases.
                Ok(()) => {
                    let m: Vec<u64> = parsed.multiplicities().unwrap().collect();
                    assert_eq!(m.iter().sum::<u64>(), events, "bit {bit}");
                    assert!(m.iter().all(|&m| m >= 1), "bit {bit}");
                }
            }
        }
        assert!(refused > 0);
    }
}

/// Lists long enough, and runs of empty lists many enough, to close blocks by entries,
/// by nodes and by a list longer than a block: the list-by-list index is still the one
/// `encode` writes.
#[test]
fn list_by_list_matches_encode_across_block_boundaries() {
    if MIRI {
        return;
    }
    let sizes: [&[usize]; 4] = [
        &[40_000, 30_000, 1, 70_000, 0, 65_536, 65_535, 2],
        &[0; 70_000],
        &[1; 140_000],
        &[65_537, 0, 0, 65_536, 1],
    ];
    for lens in sizes {
        let lists: Vec<Vec<u32>> = lens
            .iter()
            .enumerate()
            .map(|(v, &len)| {
                let step = u32::try_from(v % 3 + 1).unwrap();
                (0..u32::try_from(len).unwrap()).map(|x| x * step).collect()
            })
            .collect();
        let (offsets, targets) = csr(&lists);
        let whole = encode(&offsets, &targets).unwrap();
        let index = AdjacencyIndex::parse(&whole.index).unwrap();
        assert!(index.blocks() > 1);
        let (data, streamed) = stream(&lists, false);
        assert!(data == whole.data);
        assert!(streamed == whole.index);
    }
}
