// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The adjacency codec against the oracle: every graph of the CI corpus (sparse-id
//! families included) and generated CSRs with arbitrary `u32` targets round-trip
//! through every access path and every decoder; on corrupted bytes every decoder
//! returns exactly what the scalar decoder returns, and nothing panics.

#![forbid(unsafe_code)]

mod support;

use std::sync::Arc;

use everygraph_core::{Budget, Memory, MemoryKind, NodeId, Reservation};
use everygraph_format::adjacency::{
    Adjacency, AdjacencyIndex, BLOCK_ENTRIES, BLOCK_NODES, Batch, DecodeError, Decoder,
    EncodeError, Encoded, FormatError, IndexBuilder, ListError, append_record, encode, merge,
    union_degrees,
};
use everygraph_oracle::corpus::{Tier, specs};
use everygraph_oracle::generators::generate;
use everygraph_oracle::invariants;
use everygraph_oracle::projection::Projection;
use everygraph_oracle::{Kernel, Output, ix, to_usize};
use proptest::prelude::*;
use support::{MIRI, config, csr};

fn id(v: usize) -> NodeId {
    NodeId::try_from(v).expect("test graphs have fewer than 2^32 nodes")
}

fn list<'a>(offsets: &[u64], targets: &'a [u32], v: usize) -> &'a [u32] {
    &targets[to_usize(offsets[v])..to_usize(offsets[v + 1])]
}

/// Encodes the CSR and checks every access path of every decoder against it.
fn round_trip(offsets: &[u64], targets: &[u32]) -> Encoded {
    let encoded = encode(offsets, targets).expect("valid CSR");
    let index = AdjacencyIndex::parse(&encoded.index).expect("index written by encode");
    let n = offsets.len() - 1;
    assert_eq!(ix(index.nodes()), n);
    assert_eq!(index.entries(), targets.len() as u64);
    for (v, &o) in offsets.iter().enumerate() {
        assert_eq!(index.entry_offset(id(v)).get(), o);
    }
    // Degrees in one pass: all of them, and short runs from starts spread over the nodes.
    let n32 = id(n).get();
    let degree = |v: u32| offsets[ix(v) + 1] - offsets[ix(v)];
    let step = (n32 / if MIRI { 4 } else { 64 }).max(1);
    for start in (0..=n32).step_by(ix(step)) {
        let ends = if start == 0 {
            vec![n32, 5.min(n32)]
        } else {
            vec![(start + 5).min(n32)]
        };
        for end in ends {
            let got: Vec<u64> = index.degrees(start..end).map(u64::from).collect();
            assert_eq!(
                got,
                (start..end).map(degree).collect::<Vec<_>>(),
                "degrees {start}..{end}"
            );
        }
    }
    for decoder in Decoder::available() {
        let adj = Adjacency::new(&index, &encoded.data)
            .unwrap()
            .with_decoder(decoder);
        let name = decoder.name();
        let mut buf = Vec::new();
        let mut held = Reservation::empty(&Memory::unlimited(), "list", MemoryKind::Anonymous);
        for v in 0..n {
            let node = id(v);
            let want = list(offsets, targets, v);
            assert_eq!(ix(index.degree(node)), want.len());
            assert_eq!(
                adj.neighbors(node, &mut buf, &mut held).unwrap(),
                want,
                "{name} node {v}"
            );
            let ks: &[usize] = if MIRI {
                &[1, 5]
            } else {
                &[0, 1, 2, 3, 4, 5, 7, 8, 9]
            };
            let ends = [want.len().saturating_sub(1), want.len() + 1];
            for &k in ks.iter().chain(&ends) {
                let got = adj.neighbors_prefix(node, k, &mut buf, &mut held).unwrap();
                assert_eq!(
                    got,
                    &want[..k.min(want.len())],
                    "{name} node {v} prefix {k}"
                );
            }
        }
        // Parts of a list, from a multiple of four, to anywhere after it.
        let mut batch = Batch::default();
        for v in 0..n {
            let want = list(offsets, targets, v);
            let d = want.len();
            for from in (4..d).step_by(4).take(if MIRI { 1 } else { 4 }) {
                for to in [from + 1, from + 4, from + 5, (from + 13).min(d), d] {
                    let to = to.min(d);
                    // Room for the part and the decoders' slack, no more.
                    assert!(adj.part_entries(from, to) <= Batch::entries_for(to - from));
                    batch.reserve(adj.part_entries(from, to), 1);
                    let held = batch.heap_bytes();
                    adj.decode_part(id(v), (from, want[from - 1]), to, &mut batch)
                        .unwrap();
                    assert_eq!(batch.heap_bytes(), held, "{name} part grew");
                    assert_eq!((batch.first(), batch.len()), (id(v).get(), 1));
                    assert_eq!(
                        batch.list(0),
                        &want[from..to],
                        "{name} node {v} {from}..{to}"
                    );
                }
            }
        }
        // Batches: every block, the whole range, and ranges cut anywhere.
        let mut ranges: Vec<_> = (0..index.blocks()).map(|b| index.block_nodes(b)).collect();
        let n32 = id(n).get();
        ranges.push(0..n32);
        if !MIRI {
            ranges.extend((0..n32).step_by(7).map(|a| a..(a + 3).min(n32)));
        }
        for r in ranges {
            // Whole ranges at once, and in batches of a few entries (at least one list
            // each, never more than the budget unless a single list is longer).
            let budgets: &[usize] = if MIRI {
                &[5]
            } else {
                &[usize::MAX, 0, 1, 5, 64]
            };
            for &budget in budgets {
                let mut at = r.start;
                let mut seen = Vec::new();
                while at < r.end {
                    // Sized first, the decode does not allocate. It asks for no more
                    // than the slack and the entries it may decode: those left in the
                    // range, and of them the first list and lists up to the budget.
                    let lists = ix(r.end - at);
                    let left = to_usize(offsets[ix(r.end)] - offsets[ix(at)]);
                    let first = list(offsets, targets, ix(at)).len();
                    let most = budget.max(first).min(left);
                    let entries = adj.batch_entries(at..r.end, budget);
                    assert!(entries <= Batch::entries_for(most), "{name} {r:?}");
                    batch.reserve(entries, lists);
                    let held = batch.heap_bytes();
                    let next = adj.decode_nodes(at..r.end, budget, &mut batch).unwrap();
                    assert_eq!(batch.heap_bytes(), held, "{name} batch {r:?} grew");
                    assert_eq!(batch.first(), at);
                    assert_eq!(ix(next - at), batch.len(), "{name} batch {r:?}");
                    assert!(batch.len() == 1 || batch.targets().len() <= budget);
                    for (v, l) in batch.iter() {
                        assert_eq!(l, list(offsets, targets, v.index()), "{name} batch {r:?}");
                        seen.push(v.get());
                    }
                    assert!(next > at, "{name} no progress at {at}");
                    at = next;
                }
                assert_eq!(
                    seen,
                    r.clone().collect::<Vec<_>>(),
                    "{name} {r:?} budget {budget}"
                );
            }
            // Prefixes of some lists, in batches whose budget counts the entries decoded.
            let prefixes: &[usize] = if MIRI {
                &[3]
            } else {
                &[1, 3, 4, 8, 64, usize::MAX]
            };
            for (k, (&prefix, &budget)) in prefixes
                .iter()
                .zip([usize::MAX, 5, 0, 9, 64].iter().cycle())
                .enumerate()
            {
                let chosen = |v: u32| k == 0 || (v % 3 != 1);
                let mut at = r.start;
                while at < r.end {
                    batch.reserve(
                        adj.prefix_entries(at..r.end, prefix, budget),
                        ix(r.end - at),
                    );
                    let held = batch.heap_bytes();
                    let next = adj
                        .decode_prefixes(at..r.end, prefix, chosen, budget, &mut batch)
                        .unwrap();
                    assert_eq!(batch.heap_bytes(), held, "{name} prefix batch {r:?} grew");
                    assert_eq!((batch.first(), ix(next - at)), (at, batch.len()));
                    assert!(batch.len() == 1 || batch.targets().len() <= budget);
                    for (i, (v, l)) in batch.iter().enumerate() {
                        let want = list(offsets, targets, v.index());
                        let len = if chosen(v.get()) {
                            prefix.min(want.len())
                        } else {
                            0
                        };
                        assert_eq!(l, &want[..len], "{name} prefix {prefix}");
                        assert_eq!(batch.degree(i), want.len());
                    }
                    at = next;
                }
            }
            adj.decode_nodes(r.clone(), usize::MAX, &mut batch).unwrap();
            let all = &targets[to_usize(offsets[ix(r.start)])..to_usize(offsets[ix(r.end)])];
            assert_eq!(batch.targets(), all);
            let mut part = vec![0; all.len()];
            adj.decode_lists(r.clone(), &mut part).unwrap();
            assert_eq!(part, all, "{name} decode_lists {r:?}");
            // A window over the range's records alone decodes the same lists.
            let bytes = index.data_range(r.clone());
            let records = &encoded.data[to_usize(bytes.start)..to_usize(bytes.end)];
            let window = Adjacency::window(&index, r.clone(), records)
                .unwrap()
                .with_decoder(decoder);
            assert_eq!(window.nodes(), r);
            window
                .decode_nodes(r.clone(), usize::MAX, &mut batch)
                .unwrap();
            assert_eq!(batch.targets(), all, "{name} window {r:?}");
            for v in r.clone() {
                let got = window
                    .neighbors(NodeId::new(v), &mut buf, &mut held)
                    .unwrap();
                let want = list(offsets, targets, ix(v));
                assert_eq!(got, want, "{name} window {r:?}");
                // A part that ends the list, decoded from the window's records alone.
                if want.len() > 4 {
                    window
                        .decode_part(NodeId::new(v), (4, want[3]), want.len(), &mut batch)
                        .unwrap();
                    assert_eq!(batch.list(0), &want[4..], "{name} window part {v}");
                }
            }
            if let Some((_, short)) = records.split_last() {
                assert!(matches!(
                    Adjacency::window(&index, r.clone(), short),
                    Err(FormatError::Length { expected, actual })
                        if expected == records.len() as u64 && actual + 1 == expected
                ));
            }
        }
        let (mut o, mut t) = (vec![u64::MAX; n + 1], vec![0u32; targets.len()]);
        adj.decode_all(&mut o, &mut t).unwrap();
        assert_eq!((&o[..], &t[..]), (offsets, targets), "{name} decode_all");
    }
    encoded
}

/// The tests above go through `Decoder::available()`; this makes sure a run with a SIMD
/// feature compiled in (the Miri SSSE3 run, AArch64, wasm `simd128`) really tests it.
#[test]
fn a_simd_decoder_compiled_in_is_available() {
    let names: Vec<_> = Decoder::available().iter().map(|d| d.name()).collect();
    assert_eq!(names[0], "scalar");
    if cfg!(all(
        any(target_arch = "x86", target_arch = "x86_64"),
        target_feature = "ssse3"
    )) {
        assert!(names.contains(&"ssse3"), "{names:?}");
    }
    if cfg!(target_arch = "aarch64") {
        assert!(names.contains(&"neon"), "{names:?}");
    }
    if cfg!(all(target_arch = "wasm32", target_feature = "simd128")) {
        assert!(names.contains(&"simd128"), "{names:?}");
    }
    assert_eq!(Decoder::best().name(), *names.last().unwrap());
}

/// The analytic adjacency: the projection's lists with each kept self-loop listed once
/// (`docs/spec/graph-semantics.md`), which is what the oracle's adjacency invariants expect.
fn with_kept_loops(
    p: &Projection,
    adj: &everygraph_oracle::projection::Adjacency,
) -> (Vec<u64>, Vec<u32>) {
    let mut offsets = vec![0u64];
    let mut targets = Vec::new();
    for v in 0..adj.n() {
        let mut l = adj.list(v).to_vec();
        if p.kept_loops(v) > 0 {
            let at = l.partition_point(|&u| ix(u) < v);
            l.insert(at, id(v).get());
        }
        targets.extend(l);
        offsets.push(targets.len() as u64);
    }
    (offsets, targets)
}

/// Every graph of the CI corpus, both adjacencies: on every decoding path, or decoded
/// whole above 2^16 nodes (the sparse-id graph has two million, nearly all isolated;
/// its codes are those of `ids_and_gaps_on_every_code_boundary`). The decoded
/// out-adjacency passes the oracle's adjacency invariants.
#[test]
fn the_oracle_corpus_round_trips_on_every_path() {
    let all = specs(Tier::Ci);
    // Under Miri a sample: one graph in 40, none above 300 nodes.
    let step = if MIRI { 40 } else { 1 };
    let mut checked = 0;
    for spec in all.iter().step_by(step) {
        let g = generate(spec);
        if MIRI && g.n > 300 {
            continue;
        }
        let p = Projection::new(&g);
        let ((out_offsets, out_targets), (in_offsets, in_targets)) =
            (with_kept_loops(&p, &p.out), with_kept_loops(&p, &p.inn));
        let check = if g.n > 1 << 16 {
            encode_whole
        } else {
            round_trip
        };
        check(&in_offsets, &in_targets);
        let encoded = check(&out_offsets, &out_targets);
        let index = AdjacencyIndex::parse(&encoded.index).unwrap();
        let view = Adjacency::new(&index, &encoded.data).unwrap();
        let mut offsets = vec![0; out_offsets.len()];
        let mut targets = vec![0; out_targets.len()];
        view.decode_all(&mut offsets, &mut targets).unwrap();
        assert_eq!(
            (&offsets[..], &targets[..]),
            (&out_offsets[..], &out_targets[..])
        );
        let out = Output::Csr { offsets, targets };
        let v = invariants::check(&Kernel::Adjacency, &p, None, &out);
        assert!(v.is_empty(), "{}: {v:?}", spec.name);
        checked += 1;
    }
    assert!(checked >= if MIRI { 3 } else { 280 }, "{checked} graphs");
}

/// Encodes a CSR, and checks that it decodes whole to the same lists.
fn encode_whole(offsets: &[u64], targets: &[u32]) -> Encoded {
    let encoded = encode(offsets, targets).expect("valid CSR");
    let index = AdjacencyIndex::parse(&encoded.index).unwrap();
    let view = Adjacency::new(&index, &encoded.data).unwrap();
    let (mut o, mut t) = (vec![0; offsets.len()], vec![0; targets.len()]);
    view.decode_all(&mut o, &mut t).unwrap();
    assert_eq!((&o[..], &t[..]), (offsets, targets));
    encoded
}

/// Lists whose first neighbour and gaps sit on every boundary of the codes: one, two,
/// three and four bytes (2^8, 2^16, 2^24), the LEB128 boundaries the oracle's sparse-id
/// family aims at (2^7, 2^14, 2^21, 2^28), and the wrap of the 32-bit difference.
#[test]
fn ids_and_gaps_on_every_code_boundary() {
    let mut lists: Vec<Vec<u32>> = Vec::new();
    for k in [7u32, 8, 14, 16, 21, 24, 28, 31] {
        for gap in [(1u32 << k) - 1, 1 << k, (1 << k) + 1] {
            lists.push(vec![0, gap]);
            lists.push(vec![3, 3 + gap, u32::MAX]);
            lists.push(vec![u32::MAX - gap - 1, u32::MAX - 1]);
        }
    }
    lists.push(vec![0, u32::MAX]);
    lists.push(vec![u32::MAX]);
    lists.push((0..32).map(|i| i << 27).collect());
    lists.push(vec![]);
    let (offsets, targets) = csr(&lists);
    round_trip(&offsets, &targets);
    // Each word in its shortest code (spec § 3): the first neighbour as the zigzag of
    // its wrapping difference from the node, each next one as its gap less one.
    let encoded = encode(&offsets, &targets).unwrap();
    let index = AdjacencyIndex::parse(&encoded.index).unwrap();
    let code = |w: u32| match w {
        0..=0xff => 1,
        0x100..=0xffff => 2,
        0x1_0000..=0xff_ffff => 3,
        _ => 4,
    };
    for (v, list) in (0_u32..).zip(&lists) {
        let Some((&first, rest)) = list.split_first() else {
            continue;
        };
        let d = first.wrapping_sub(v).cast_signed();
        let zigzag = ((d << 1) ^ (d >> 31)).cast_unsigned();
        let gaps = rest.iter().zip(list).map(|(&b, &a)| b - a - 1);
        let words: u64 = std::iter::once(zigzag).chain(gaps).map(code).sum();
        let range = index.record_range(id(v as usize));
        assert_eq!(
            range.end - range.start,
            list.len().div_ceil(4) as u64 + words,
            "{list:?}"
        );
    }
}

/// Id-width agnostic: shifting every target by a constant leaves every record but the
/// first word of each the same, so the size changes by at most 4 bytes per list.
#[test]
fn record_size_does_not_depend_on_where_the_ids_are() {
    let lists: Vec<Vec<u32>> = (0..if MIRI { 12u32 } else { 64 })
        .map(|v| (0..v).map(|i| 3 * i + v).collect())
        .collect();
    let size = |shift: u32| {
        let mut offsets = vec![0u64];
        let mut targets = Vec::new();
        for l in &lists {
            targets.extend(l.iter().map(|x| x + shift));
            offsets.push(targets.len() as u64);
        }
        round_trip(&offsets, &targets).data.len()
    };
    let base = size(0);
    for shift in [1 << 20, 1 << 30, 3 << 30] {
        let s = size(shift);
        assert!(
            s >= base && s <= base + 4 * lists.len(),
            "shift {shift}: {s} vs {base}"
        );
    }
}

fn arb_target() -> impl Strategy<Value = u32> {
    prop_oneof![
        0u32..64,
        any::<u32>(),
        (u32::MAX - 64)..=u32::MAX,
        (2u32..32).prop_flat_map(|k| ((1u32 << k) - 2)..=(1u32 << k) + 2),
    ]
}

fn arb_csr() -> impl Strategy<Value = (Vec<u64>, Vec<u32>)> {
    let (lists, longest) = if MIRI { (6, 12) } else { (24, 70) };
    proptest::collection::vec(
        proptest::collection::btree_set(arb_target(), 0..longest),
        0..lists,
    )
    .prop_map(|lists| {
        let mut offsets = vec![0u64];
        let mut targets = Vec::new();
        for l in lists {
            targets.extend(l);
            offsets.push(targets.len() as u64);
        }
        (offsets, targets)
    })
}

/// The error of a list read with no budget: its record's.
fn decode(e: ListError) -> DecodeError {
    match e {
        ListError::Decode(e) => e,
        e => panic!("{e}"),
    }
}

/// What every read of an adjacency returns, errors included.
fn outcomes(adj: Adjacency<'_>) -> Vec<Result<Vec<u32>, DecodeError>> {
    let index = adj.index();
    let mut out = Vec::new();
    let mut buf = Vec::new();
    let mut held = Reservation::empty(&Memory::unlimited(), "list", MemoryKind::Anonymous);
    for v in 0..index.nodes() {
        let id = NodeId::new(v);
        out.push(
            adj.neighbors(id, &mut buf, &mut held)
                .map(<[u32]>::to_vec)
                .map_err(decode),
        );
        for k in [1, 3, 4, 6] {
            out.push(
                adj.neighbors_prefix(id, k, &mut buf, &mut held)
                    .map(<[u32]>::to_vec)
                    .map_err(decode),
            );
        }
    }
    let mut batch = Batch::default();
    // Parts from entry 4 or 8, after any running value: the decoders agree on it too.
    for v in 0..index.nodes() {
        let d = ix(index.degree(NodeId::new(v)));
        for (from, to) in [(4, 5), (4, 9), (4, d), (8, d)] {
            if from < to && to <= d {
                let got = adj.decode_part(NodeId::new(v), (from, v ^ 0x5bd1), to, &mut batch);
                out.push(got.map(|()| batch.list(0).to_vec()));
            }
        }
    }
    for b in 0..index.blocks() {
        for prefix in [usize::MAX, 1, 4, 6] {
            out.push(
                adj.decode_prefixes(
                    index.block_nodes(b),
                    prefix,
                    |v| v % 3 != 1,
                    usize::MAX,
                    &mut batch,
                )
                .map(|_| batch.targets().to_vec()),
            );
        }
    }
    let mut offsets = vec![0; ix(index.nodes()) + 1];
    let mut targets = vec![0; to_usize(index.entries())];
    out.push(adj.decode_all(&mut offsets, &mut targets).map(|()| targets));
    out
}

fn decoders_agree(index_bytes: &[u8], data: &[u8]) {
    let Ok(index) = AdjacencyIndex::parse(index_bytes) else {
        return;
    };
    let Ok(adj) = Adjacency::new(&index, data) else {
        return;
    };
    let reference = outcomes(adj.with_decoder(Decoder::SCALAR));
    for decoder in Decoder::available() {
        assert_eq!(adj.with_decoder(decoder).decoder(), decoder);
        assert_eq!(
            outcomes(adj.with_decoder(decoder)),
            reference,
            "{}",
            decoder.name()
        );
        apis_agree(adj.with_decoder(decoder));
    }
}

/// The APIs agree on the same bytes: a batch or the whole graph decodes only if every
/// list in it decodes on its own, and then to the same lists.
fn apis_agree(adj: Adjacency<'_>) {
    let index = adj.index();
    let mut buf = Vec::new();
    let mut held = Reservation::empty(&Memory::unlimited(), "list", MemoryKind::Anonymous);
    let lists: Vec<_> = (0..index.nodes())
        .map(|v| {
            adj.neighbors(NodeId::new(v), &mut buf, &mut held)
                .map(<[u32]>::to_vec)
        })
        .collect();
    let mut batch = Batch::default();
    // A part that ends the list decodes where the whole list does, to the same entries.
    for (v, list) in lists.iter().enumerate() {
        let id = NodeId::new(u32::try_from(v).unwrap());
        let d = ix(index.degree(id));
        if d > 4 {
            let prev = list.as_ref().map_or(0, |l| l[3]);
            let got = adj.decode_part(id, (4, prev), d, &mut batch);
            assert_eq!(got.is_ok(), list.is_ok(), "node {v}");
            if let Ok(l) = list {
                assert_eq!(batch.list(0), &l[4..], "node {v}");
            }
        }
    }
    for b in 0..index.blocks() {
        let nodes = index.block_nodes(b);
        let all_ok = lists[ix(nodes.start)..ix(nodes.end)]
            .iter()
            .all(Result::is_ok);
        let got = adj.decode_nodes(nodes.clone(), usize::MAX, &mut batch);
        assert_eq!(got.is_ok(), all_ok, "block {b}");
        if let Err(e) = got {
            assert!(
                lists[ix(e.first)].is_err(),
                "the batch error names a node whose list fails"
            );
        }
        for (v, l) in batch.iter() {
            assert_eq!(Ok(l.to_vec()), lists[v.index()], "block {b}");
        }
        // A prefix batch decodes where each prefix decodes on its own, to the same.
        for k in [1, 4, 6] {
            let alone: Vec<_> = nodes
                .clone()
                .map(|v| {
                    adj.neighbors_prefix(NodeId::new(v), k, &mut buf, &mut held)
                        .map(<[u32]>::to_vec)
                })
                .collect();
            let got = adj.decode_prefixes(nodes.clone(), k, |_| true, usize::MAX, &mut batch);
            assert_eq!(
                got.is_ok(),
                alone.iter().all(Result::is_ok),
                "block {b} prefix {k}"
            );
            for (v, l) in batch.iter() {
                assert_eq!(
                    Ok(l.to_vec()),
                    alone[ix(v.get() - nodes.start)],
                    "block {b}"
                );
            }
        }
    }
    let mut offsets = vec![0; ix(index.nodes()) + 1];
    let mut targets = vec![0; to_usize(index.entries())];
    let all = adj.decode_all(&mut offsets, &mut targets);
    assert_eq!(all.is_ok(), lists.iter().all(Result::is_ok));
    if all.is_ok() {
        let concatenated: Vec<u32> = lists.into_iter().flat_map(Result::unwrap).collect();
        assert_eq!(targets, concatenated);
    }
}

/// One damaged byte in node 0's record: every API must report the damage at node 0.
/// With records checked only where a batch ends, `decode_nodes` and `decode_all` would
/// return `[128, 0]` while `neighbors(0)` failed. A damaged control byte that puts a
/// later word past the end of the data is an error of a part read too.
#[test]
fn one_damaged_byte_is_an_error_at_its_node_in_every_api() {
    let mut e = encode(&[0, 1, 2], &[0, 129]).unwrap();
    assert_eq!(e.data, [0x00, 0x00, 0x01, 0x00, 0x01]);
    e.data[0] = 0x01;
    let index = AdjacencyIndex::parse(&e.index).unwrap();
    let at_node_0 = DecodeError { first: 0, end: 1 };
    for decoder in Decoder::available() {
        let adj = Adjacency::new(&index, &e.data)
            .unwrap()
            .with_decoder(decoder);
        let name = decoder.name();
        let mut buf = Vec::new();
        let mut held = Reservation::empty(&Memory::unlimited(), "list", MemoryKind::Anonymous);
        assert_eq!(
            adj.neighbors(NodeId::new(0), &mut buf, &mut held),
            Err(ListError::Decode(at_node_0)),
            "{name}"
        );
        assert_eq!(
            adj.neighbors(NodeId::new(1), &mut buf, &mut held),
            Ok(&[129][..]),
            "{name}"
        );
        let mut batch = Batch::default();
        assert_eq!(
            adj.decode_nodes(0..2, usize::MAX, &mut batch),
            Err(at_node_0),
            "{name}"
        );
        assert!(batch.is_empty(), "{name}");
        assert_eq!(
            adj.decode_nodes(1..2, usize::MAX, &mut batch),
            Ok(2),
            "{name}"
        );
        assert_eq!(batch.targets(), [129], "{name}");
        let (mut offsets, mut targets) = (vec![0; 3], vec![0; 2]);
        assert_eq!(
            adj.decode_all(&mut offsets, &mut targets),
            Err(at_node_0),
            "{name}"
        );
        apis_agree(adj);
    }
    // Six entries of one byte each; the first group's control byte then claims four
    // words of four bytes, so word 4 starts at byte 18 of an 8-byte record.
    let mut e = encode(&[0, 6], &[0, 1, 2, 3, 4, 5]).unwrap();
    assert_eq!(e.data.len(), 8);
    e.data[0] = 0xff;
    let index = AdjacencyIndex::parse(&e.index).unwrap();
    for decoder in Decoder::available() {
        let adj = Adjacency::new(&index, &e.data)
            .unwrap()
            .with_decoder(decoder);
        assert_eq!(
            adj.decode_part(id(0), (4, 3), 6, &mut Batch::default()),
            Err(at_node_0),
            "{}",
            decoder.name()
        );
    }
}

/// The check of `a_merge_is_the_encoded_union`: the merge of the first lists of `a` and
/// `b`, as many as the shorter has, against `encode` of their unions.
fn merge_is_the_encoded_union(a: (Vec<u64>, Vec<u32>), b: (Vec<u64>, Vec<u32>)) {
    let n = (a.0.len()).min(b.0.len()) - 1;
    let cut = |(o, t): &(Vec<u64>, Vec<u32>)| (o[..=n].to_vec(), t[..to_usize(o[n])].to_vec());
    let (a, b) = (cut(&a), cut(&b));
    let (mut offsets, mut targets) = (vec![0u64], Vec::new());
    for v in 0..n {
        let mut union: Vec<u32> = list(&a.0, &a.1, v)
            .iter()
            .chain(list(&b.0, &b.1, v))
            .copied()
            .collect();
        union.sort_unstable();
        union.dedup();
        targets.extend(union);
        offsets.push(targets.len() as u64);
    }
    let (ea, eb) = (encode(&a.0, &a.1).unwrap(), encode(&b.0, &b.1).unwrap());
    let (ia, ib) = (
        AdjacencyIndex::parse(&ea.index).unwrap(),
        AdjacencyIndex::parse(&eb.index).unwrap(),
    );
    let (merged, held) = merge(
        &Adjacency::new(&ia, &ea.data).unwrap(),
        &Adjacency::new(&ib, &eb.data).unwrap(),
        &Memory::unlimited(),
    )
    .unwrap();
    assert!(merged == encode(&offsets, &targets).unwrap());
    // What it keeps, and no more, stays reserved.
    assert_eq!(
        held.bytes(),
        (merged.data.len() + merged.index.len()) as u64
    );
    // Its first step holds the entry and byte offsets, two `u64` for each node and one
    // more: a budget one byte short of them is refused at once, for them.
    let offsets_bytes = 16 * (n as u64 + 1);
    let short = Memory::from(Arc::new(Budget::new(offsets_bytes - 1)));
    let refused = merge(
        &Adjacency::new(&ia, &ea.data).unwrap(),
        &Adjacency::new(&ib, &eb.data).unwrap(),
        &short,
    )
    .err();
    assert!(
        matches!(&refused, Some(EncodeError::Budget(e)) if e.needed == offsets_bytes),
        "{refused:?}"
    );
    // The degrees of the union, a node's own entry counted twice.
    let mut degrees = vec![0_u32; n];
    union_degrees(
        &Adjacency::new(&ia, &ea.data).unwrap(),
        &Adjacency::new(&ib, &eb.data).unwrap(),
        &Memory::unlimited(),
        &mut degrees,
    )
    .unwrap();
    let want: Vec<u32> = (0..n)
        .map(|v| {
            let l = list(&offsets, &targets, v);
            let own = l.contains(&u32::try_from(v).unwrap());
            u32::try_from(l.len() + usize::from(own)).unwrap()
        })
        .collect();
    assert_eq!(degrees, want);
}

/// Graphs with more nodes than one task of `merge` holds, so that the tasks' pieces of
/// the output start past its beginning.
#[test]
fn a_merge_over_many_tasks_is_the_encoded_union() {
    if MIRI {
        return;
    }
    let lists = |seed: u32| -> Vec<Vec<u32>> {
        (0..(3 << 12) + 5)
            .map(|v: u32| {
                (0..(v ^ seed) % 5)
                    .map(|k| (v * 7 + k * seed) % 9_000)
                    .collect::<std::collections::BTreeSet<_>>()
                    .into_iter()
                    .collect()
            })
            .collect()
    };
    merge_is_the_encoded_union(csr(&lists(3)), csr(&lists(11)));
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn arbitrary_csrs_round_trip((offsets, targets) in arb_csr()) {
        round_trip(&offsets, &targets);
    }

    /// `merge` gives the bytes `encode` gives for the union of the lists.
    #[test]
    fn a_merge_is_the_encoded_union((a, b) in (arb_csr(), arb_csr())) {
        merge_is_the_encoded_union(a, b);
    }

    #[test]
    fn decoders_agree_on_corrupted_records(
        (offsets, targets) in arb_csr(),
        hits in proptest::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..6),
    ) {
        let mut e = encode(&offsets, &targets).unwrap();
        if !e.data.is_empty() {
            for (at, byte) in hits {
                let i = at.index(e.data.len());
                e.data[i] = byte;
            }
        }
        decoders_agree(&e.index, &e.data);
    }

    #[test]
    fn corrupted_or_truncated_indexes_are_refused_or_read_safely(
        (offsets, targets) in arb_csr(),
        at in any::<prop::sample::Index>(),
        byte in any::<u8>(),
        cut in any::<prop::sample::Index>(),
    ) {
        let e = encode(&offsets, &targets).unwrap();
        let mut index = e.index.clone();
        let i = at.index(index.len());
        index[i] = byte;
        decoders_agree(&index, &e.data);
        let cut = cut.index(e.index.len());
        prop_assert!(AdjacencyIndex::parse(&e.index[..cut]).is_err());
        prop_assert!(AdjacencyIndex::parse(&e.index).and_then(|ix| Adjacency::new(&ix, &e.data[..e.data.len().saturating_sub(1)]).map(|_| ())).is_err() || e.data.is_empty());
    }
}

/// A window of a data part of more than 4 GiB: node 1's record starts past 2^32, so its
/// offsets fit a 32-bit `usize` only relative to the window, and they decode there.
/// Node 0 has a record of 5 GB that no test holds, of the longest list there is
/// (2^32 − 1 entries): the index that names it is accepted.
#[test]
fn a_window_past_4_gib_decodes_on_every_target() {
    let hub = u32::MAX;
    let mut builder = IndexBuilder::new(&Memory::unlimited(), 3).unwrap();
    builder
        .push(hub, u64::from(hub.div_ceil(4)) + u64::from(hub))
        .unwrap();
    let mut record = Vec::new();
    let degree = append_record(1, [0, 2], &mut record).unwrap();
    builder.push(degree, record.len() as u64).unwrap();
    builder.push(0, 0).unwrap();
    let bytes = builder.finish(false).unwrap();
    let index = AdjacencyIndex::parse(&bytes).unwrap();
    assert!(index.data_range(1..2).start > u64::from(u32::MAX));
    let (mut buf, mut batch) = (Vec::new(), Batch::default());
    let mut held = Reservation::empty(&Memory::unlimited(), "list", MemoryKind::Anonymous);
    for decoder in Decoder::available() {
        let window = Adjacency::window(&index, 1..3, &record)
            .unwrap()
            .with_decoder(decoder);
        assert_eq!(
            window.neighbors(id(1), &mut buf, &mut held).unwrap(),
            &[0, 2]
        );
        assert_eq!(window.decode_nodes(1..3, 8192, &mut batch).unwrap(), 3);
        assert_eq!(batch.list(0), &[0, 2]);
    }
}

/// A list whose buffer the budget cannot hold is refused before it is allocated, with
/// nothing left reserved (D-19); with the budget it needs, the reservation holds the
/// buffer, and the budget's use is that reservation.
#[test]
fn a_list_larger_than_the_budget_is_refused() {
    let d: u32 = 10_000;
    let e = encode(
        &[0, u64::from(d), u64::from(d)],
        &(0..d).collect::<Vec<_>>(),
    )
    .unwrap();
    let index = AdjacencyIndex::parse(&e.index).unwrap();
    let adj = Adjacency::new(&index, &e.data).unwrap();
    let list_bytes = u64::from(d) * 4;
    for (limit, fits) in [(list_bytes / 2, false), (2 * list_bytes, true)] {
        let budget = Arc::new(Budget::new(limit));
        let memory = Memory::new(budget.clone());
        let mut held = Reservation::empty(&memory, "list", MemoryKind::Anonymous);
        let mut buf = Vec::new();
        for k in [5_000, usize::MAX] {
            let got = adj.neighbors_prefix(NodeId::new(0), k, &mut buf, &mut held);
            match got {
                Ok(list) => assert!(fits && list.len() == k.min(ix(d)), "{limit}"),
                Err(e) => assert!(!fits && matches!(e, ListError::Budget(_)), "{limit}: {e}"),
            }
            assert!(held.bytes() >= (buf.capacity() * 4) as u64, "{limit}");
            assert_eq!(budget.used(), held.bytes(), "{limit}");
            if !fits {
                assert_eq!((held.bytes(), buf.capacity()), (0, 0), "{limit}");
            }
        }
        let got = adj.neighbors(NodeId::new(0), &mut buf, &mut held);
        assert_eq!(got.is_ok(), fits, "{limit}");
        assert_eq!(budget.used(), held.bytes(), "{limit}");
        drop(held);
        assert_eq!(budget.used(), 0);
    }
}

/// The block directory is greedy and node-aligned: a block ends before the list that
/// would take it past `BLOCK_ENTRIES` entries, or at `BLOCK_NODES` nodes; a longer list,
/// the first one included, is a block of its own; lists that fill it exactly share it.
#[test]
#[cfg_attr(miri, ignore = "lists of 2^16 entries: 12 minutes under Miri")]
fn a_list_longer_than_a_block_is_a_block_of_its_own() {
    let long = to_usize(BLOCK_ENTRIES) + 1;
    let n = long + 3;
    for at in [0, 1] {
        let mut offsets = vec![0_u64];
        let mut targets: Vec<u32> = Vec::new();
        for v in 0..n {
            if v == at {
                targets.extend((0..n).filter(|&u| u != v).take(long).map(|u| id(u).get()));
            } else if v < 3 {
                targets.push(u32::from(v == 0));
            }
            offsets.push(targets.len() as u64);
        }
        let index = AdjacencyIndex::parse(&encode(&offsets, &targets).unwrap().index).unwrap();
        let blocks: Vec<_> = (0..index.blocks()).map(|b| index.block_nodes(b)).collect();
        // After the long list, the rest is cut only by the node count of a block.
        let rest = at + 1;
        let mut want: Vec<_> = (0..rest).map(|v| id(v).get()..id(v + 1).get()).collect();
        want.extend([
            id(rest).get()..id(rest + BLOCK_NODES).get(),
            id(rest + BLOCK_NODES).get()..id(n).get(),
        ]);
        assert_eq!(blocks, want, "the long list at node {at}");
    }
    // Two lists that fill a block exactly share it; the next list starts another.
    let half = to_usize(BLOCK_ENTRIES) / 2;
    let mut offsets = vec![0_u64];
    let mut targets: Vec<u32> = Vec::new();
    for _ in 0..2 {
        targets.extend((1..=half).map(|u| id(u).get()));
        offsets.push(targets.len() as u64);
    }
    targets.push(0);
    offsets.extend([targets.len() as u64; 2]);
    let index = AdjacencyIndex::parse(&encode(&offsets, &targets).unwrap().index).unwrap();
    let blocks: Vec<_> = (0..index.blocks()).map(|b| index.block_nodes(b)).collect();
    assert_eq!(blocks, [0..2, 2..4]);
}

/// A batch takes every list that fits its entries: lists of 2, 3 and 4 entries in a
/// batch of 5 take the first two. It is empty only without a list, and frees what it
/// held beyond what it is shrunk to.
#[test]
fn a_batch_takes_every_list_that_fits_and_frees_what_it_is_shrunk_from() {
    let (offsets, targets) = ([0_u64, 2, 5, 9], [1_u32, 2, 0, 2, 3, 0, 1, 2, 3]);
    let encoded = encode(&offsets, &targets).unwrap();
    let index = AdjacencyIndex::parse(&encoded.index).unwrap();
    let adj = Adjacency::new(&index, &encoded.data).unwrap();
    let mut batch = Batch::default();
    assert!(batch.is_empty());
    assert_eq!(adj.decode_nodes(0..3, 5, &mut batch).unwrap(), 2);
    assert_eq!((batch.len(), batch.is_empty()), (2, false));
    assert_eq!(batch.targets(), &targets[..5]);
    batch.reserve(1000, 100);
    batch.shrink_to(5, 2);
    assert!(batch.is_empty());
    let (entries, lists) = batch.capacity();
    assert!(
        entries < 1000 && lists < 100,
        "{entries} entries, {lists} lists"
    );
    // A part of a list is the batch's one list and all its entries; a damaged record is
    // refused as the range of its one node.
    let (offsets, targets) = ([0_u64, 8, 8], [1_u32, 2, 3, 4, 5, 6, 7, 8]);
    let mut encoded = encode(&offsets, &targets).unwrap();
    let index = AdjacencyIndex::parse(&encoded.index).unwrap();
    let adj = Adjacency::new(&index, &encoded.data).unwrap();
    adj.decode_part(id(0), (4, 4), 8, &mut batch).unwrap();
    assert_eq!((batch.targets(), batch.len()), (&targets[4..], 1));
    // The second group's words claim four bytes each.
    encoded.data[1] = 0xFF;
    let adj = Adjacency::new(&index, &encoded.data).unwrap();
    assert_eq!(
        adj.decode_part(id(0), (4, 4), 8, &mut batch),
        Err(DecodeError { first: 0, end: 1 })
    );
}
