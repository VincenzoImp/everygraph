// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The adjacency reader on untrusted bytes: it must never panic or read out of bounds,
//! and every decoder must return exactly what the scalar decoder returns.
//!
//! The first byte picks the mode:
//! - even: the rest is raw input, a little-endian `u16` length of the index part, the
//!   index part, and the data part;
//! - odd: the rest describes a small CSR (lists cut from the bytes), which is encoded,
//!   decoded back (it must round-trip), and then damaged — truncated, or with bytes overwritten — as the input's tail says.
//!   This reaches records that decode deep before they go wrong, which raw input rarely
//!   does.

use everygraph_core::{Memory, MemoryKind, NodeId, Reservation};
use everygraph_format::adjacency::{
    Adjacency, AdjacencyIndex, Batch, DecodeError, Decoder, ListError, encode,
};
use everygraph_fuzz_harness::{Linear, Outcome, Target};

pub const TARGET: Target = Target {
    name: "adjacency",
    run,
    // Work: values decoded, plus one per call. Stream VByte stores each value in at
    // least one data byte, so a pass decodes at most one value per input byte; there are
    // about six passes per decoder and up to four decoders. Heap: the lists of each pass
    // (a `Vec` per call) and the offsets of `decode_all`.
    work: Linear {
        per_byte: 64,
        fixed: 1 << 16,
    },
    heap: Linear {
        per_byte: 1024,
        fixed: 1 << 20,
    },
    file: None,
};

type Decoded = Result<Vec<u32>, DecodeError>;

/// The error of a list read with no budget: its record's.
fn decode(e: ListError) -> DecodeError {
    match e {
        ListError::Decode(e) => e,
        ListError::Memory(e) => panic!("{e}"),
    }
}

fn outcomes(adj: Adjacency<'_>, seen: &mut Outcome) -> Vec<Decoded> {
    let index = adj.index();
    let mut out = Vec::new();
    let mut buf = Vec::new();
    let mut held = Reservation::empty(&Memory::unlimited(), "list", MemoryKind::Anonymous);
    for v in 0..index.nodes().min(4096) {
        let id = NodeId::new(v);
        out.push(
            adj.neighbors(id, &mut buf, &mut held)
                .map(<[u32]>::to_vec)
                .map_err(decode),
        );
        out.push(
            adj.neighbors_prefix(id, 5, &mut buf, &mut held)
                .map(<[u32]>::to_vec)
                .map_err(decode),
        );
    }
    let mut batch = Batch::default();
    for v in 0..index.nodes().min(4096) {
        let d = index.degree(NodeId::new(v)) as usize;
        if d > 4 {
            let got = adj.decode_part(NodeId::new(v), (4, v), d, &mut batch);
            out.push(got.map(|()| batch.list(0).to_vec()));
        }
    }
    for b in 0..index.blocks().min(64) {
        let nodes = index.block_nodes(b);
        for prefix in [usize::MAX, 6] {
            let mut at = nodes.start;
            while at < nodes.end {
                match adj.decode_prefixes(at..nodes.end, prefix, |v| v % 3 != 1, 7, &mut batch) {
                    Ok(next) => {
                        out.push(Ok(batch.targets().to_vec()));
                        at = next;
                    }
                    Err(e) => {
                        out.push(Err(e));
                        break;
                    }
                }
            }
        }
    }
    if index.entries() <= 1 << 20 {
        let mut offsets = vec![0; index.nodes() as usize + 1];
        let mut targets = vec![0; index.entries() as usize];
        out.push(adj.decode_all(&mut offsets, &mut targets).map(|()| targets));
    }
    for o in &out {
        seen.work(1 + o.as_ref().map_or(0, Vec::len));
    }
    out
}

fn check(index: &[u8], data: &[u8], seen: &mut Outcome) {
    let Ok(index) = AdjacencyIndex::parse(index) else {
        return;
    };
    // Bound the work per input: the header may claim many nodes in a short index only
    // if the index really is that long.
    if index.nodes() > 1 << 16 {
        return;
    }
    let Ok(adj) = Adjacency::new(&index, data) else {
        return;
    };
    let reference = outcomes(adj.with_decoder(Decoder::SCALAR), seen);
    seen.see(&reference);
    for decoder in Decoder::available() {
        assert_eq!(
            outcomes(adj.with_decoder(decoder), seen),
            reference,
            "{}",
            decoder.name()
        );
    }
    apis_agree(adj, data);
}

/// A block, or the whole graph, decodes only if each of its lists decodes on its own,
/// and then to the same lists; a window over a block's records decodes as the block.
fn apis_agree(adj: Adjacency<'_>, data: &[u8]) {
    let index = adj.index();
    let mut buf = Vec::new();
    let mut held = Reservation::empty(&Memory::unlimited(), "list", MemoryKind::Anonymous);
    let lists: Vec<Decoded> = (0..index.nodes())
        .map(|v| {
            adj.neighbors(NodeId::new(v), &mut buf, &mut held)
                .map(<[u32]>::to_vec)
                .map_err(decode)
        })
        .collect();
    let mut batch = Batch::default();
    for b in 0..index.blocks() {
        let nodes = index.block_nodes(b);
        let own = &lists[nodes.start as usize..nodes.end as usize];
        let got = adj.decode_nodes(nodes.clone(), usize::MAX, &mut batch);
        assert_eq!(got.is_ok(), own.iter().all(Result::is_ok), "block {b}");
        for ((_, l), want) in batch.iter().zip(own) {
            assert_eq!(Ok(l.to_vec()), *want, "block {b}");
        }
        let bytes = index.data_range(nodes.clone());
        let records = &data[bytes.start as usize..bytes.end as usize];
        let window = Adjacency::window(index, nodes.clone(), records)
            .expect("the records of a block")
            .with_decoder(adj.decoder());
        let mut part = Batch::default();
        let alone = window.decode_nodes(nodes, usize::MAX, &mut part);
        assert_eq!(alone.is_ok(), got.is_ok(), "window of block {b}");
        if alone.is_ok() {
            assert_eq!(part.targets(), batch.targets(), "window of block {b}");
        }
    }
    if index.entries() <= 1 << 20 {
        let mut offsets = vec![0; index.nodes() as usize + 1];
        let mut targets = vec![0; index.entries() as usize];
        let all = adj.decode_all(&mut offsets, &mut targets);
        assert_eq!(all.is_ok(), lists.iter().all(Result::is_ok));
        if all.is_ok() {
            let want: Vec<u32> = lists.into_iter().flat_map(Result::unwrap).collect();
            assert_eq!(targets, want);
        }
    }
}

/// What `encode` wrote decodes to the lists it was given.
fn round_trip(index: &[u8], data: &[u8], offsets: &[u64], targets: &[u32]) {
    let index = AdjacencyIndex::parse(index).expect("an encoded index parses");
    let adj = Adjacency::new(&index, data).expect("encoded data opens");
    let mut got_offsets = vec![0; offsets.len()];
    let mut got = vec![0; targets.len()];
    adj.decode_all(&mut got_offsets, &mut got)
        .expect("encoded lists decode");
    assert_eq!(
        (got_offsets.as_slice(), got.as_slice()),
        (offsets, targets),
        "a round trip changed the lists"
    );
}

fn structured(bytes: &[u8], seen: &mut Outcome) {
    let (lists, damage) = bytes.split_at(bytes.len() / 2);
    let mut offsets = vec![0u64];
    let mut targets: Vec<u32> = Vec::new();
    for chunk in lists.chunks(9) {
        let mut x = u32::from(chunk[0]) << (chunk[0] % 25);
        let mut list = Vec::new();
        for &b in &chunk[1..] {
            x = x.wrapping_add(1 + (u32::from(b) << (b % 29)));
            if list.last().is_some_and(|&l| x <= l) {
                break;
            }
            list.push(x);
        }
        targets.extend(&list);
        offsets.push(targets.len() as u64);
    }
    let Ok(mut e) = encode(&offsets, &targets) else {
        return;
    };
    round_trip(&e.index, &e.data, &offsets, &targets);
    let mut d = damage.chunks_exact(3);
    if let Some(first) = d.next() {
        if first[0] & 1 == 1 && !e.data.is_empty() {
            let cut = usize::from(u16::from_le_bytes([first[1], first[2]])) % e.data.len();
            e.data.truncate(cut);
        }
    }
    for hit in d {
        let part = if hit[0] & 1 == 0 {
            &mut e.data
        } else {
            &mut e.index
        };
        if !part.is_empty() {
            let i = usize::from(hit[0] >> 1) * 257 % part.len();
            part[i] = hit[1] ^ hit[2];
        }
    }
    check(&e.index, &e.data, seen);
}

fn run(bytes: &[u8], seen: &mut Outcome) {
    let Some((&mode, rest)) = bytes.split_first() else {
        return;
    };
    if mode & 1 == 1 {
        structured(rest, seen);
    } else if rest.len() >= 2 {
        let len = usize::from(u16::from_le_bytes([rest[0], rest[1]])).min(rest.len() - 2);
        let (index, data) = rest[2..].split_at(len);
        check(index, data, seen);
    }
}
