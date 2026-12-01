// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The three storage arms of the timed comparison, as one source over the compressed
//! adjacency:
//!
//! - **base**: the compressed adjacency as it is; a list is decoded whole by one task.
//! - **chunked(C)**: every list of more than C entries is also stored as chunks of C
//!   entries, each a record of its own that decodes without the chunks before it (what
//!   restart points in the record give). A hub list is decoded by the chunks in parallel;
//!   a part or a prefix decodes only the chunks it meets. Each hub's chunks are a small
//!   adjacency of their own (the product encoder and decoder, so decode speed is the
//!   product's); the chunk heads are kept for skipping.
//! - **resident(T)**: every list of more than T entries is held raw in memory beside the
//!   compressed adjacency (r5 T5), and handed out without decode.
//!
//! The lists of other nodes go to the product source unchanged. The arm hands out the
//! same lists as the product source; every kernel's result hash must agree across arms.

use std::ops::Range;

use everygraph_core::{Memory, NodeId};
use everygraph_format::adjacency::{Adjacency, AdjacencyIndex, encode};
use everygraph_kernels::edge_map::{Compressed, DecodeReader, Error, Source};
use rayon::prelude::*;

/// One hub's chunks.
pub struct Chunks {
    index: AdjacencyIndex,
    data: Vec<u8>,
    /// The first entry of each chunk.
    pub heads: Vec<u32>,
}

impl Chunks {
    fn adjacency(&self) -> Adjacency<'_> {
        Adjacency::new(&self.index, &self.data).expect("chunks")
    }
}

pub enum Kind {
    Base,
    Chunked {
        c: usize,
        hubs: Vec<Chunks>,
    },
    Resident {
        offsets: Vec<u64>,
        targets: Vec<u32>,
    },
}

pub struct Arm<'a> {
    pub name: String,
    pub base: &'a Compressed<'a>,
    pub kind: Kind,
    /// Hub nodes, increasing.
    pub hubs: Vec<u32>,
    /// Per node: its rank in `hubs`, or `u32::MAX`.
    slot: Vec<u32>,
}

pub struct ArmReader {
    inner: DecodeReader,
    buf: Vec<u32>,
}

/// The first `k` entries of chunk `j`, into `buf[..k]`.
fn cadj_prefix(adj: &Adjacency<'_>, j: usize, k: usize, buf: &mut Vec<u32>) {
    let got = adj
        .neighbors_prefix(NodeId::new(j as u32), k, buf)
        .expect("a chunk")
        .len();
    assert_eq!(got, k);
}

/// Lists of at least this many chunks are decoded in parallel pieces.
const PAR_CHUNKS: usize = 4;

impl<'a> Arm<'a> {
    pub fn base(base: &'a Compressed<'a>) -> Self {
        Self {
            name: "base".into(),
            base,
            kind: Kind::Base,
            hubs: Vec::new(),
            slot: Vec::new(),
        }
    }

    fn hubs_over(adj: &Adjacency<'_>, t: usize) -> Vec<u32> {
        let index = adj.index();
        (0..index.nodes())
            .filter(|&v| index.degree(NodeId::new(v)) as usize > t)
            .collect()
    }

    fn slots(n: u32, hubs: &[u32]) -> Vec<u32> {
        let mut slot = vec![u32::MAX; n as usize];
        for (i, &h) in hubs.iter().enumerate() {
            slot[h as usize] = i as u32;
        }
        slot
    }

    pub fn chunked(base: &'a Compressed<'a>, adj: &Adjacency<'_>, c: usize) -> Self {
        let hubs = Self::hubs_over(adj, c);
        let chunks: Vec<Chunks> = hubs
            .par_iter()
            .map_init(Vec::new, |buf, &h| {
                let list = adj.neighbors(NodeId::new(h), buf).expect("a list");
                let d = list.len();
                let offsets: Vec<u64> = (0..d.div_ceil(c))
                    .map(|j| (j * c) as u64)
                    .chain(std::iter::once(d as u64))
                    .collect();
                let heads = (0..d.div_ceil(c)).map(|j| list[j * c]).collect();
                let e = encode(&offsets, list).expect("encode chunks");
                Chunks {
                    index: AdjacencyIndex::parse(&e.index).expect("an index"),
                    data: e.data,
                    heads,
                }
            })
            .collect();
        Self {
            name: format!("chunked-{c}"),
            base,
            slot: Self::slots(adj.index().nodes(), &hubs),
            hubs,
            kind: Kind::Chunked { c, hubs: chunks },
        }
    }

    pub fn resident(base: &'a Compressed<'a>, adj: &Adjacency<'_>, t: usize) -> Self {
        let hubs = Self::hubs_over(adj, t);
        let index = adj.index();
        let mut offsets = vec![0u64];
        for &h in &hubs {
            offsets.push(offsets.last().unwrap() + u64::from(index.degree(NodeId::new(h))));
        }
        let mut targets = vec![0u32; *offsets.last().unwrap() as usize];
        let mut parts: Vec<(u32, &mut [u32])> = Vec::with_capacity(hubs.len());
        let mut rest = &mut targets[..];
        for (i, &h) in hubs.iter().enumerate() {
            let (p, r) = rest.split_at_mut((offsets[i + 1] - offsets[i]) as usize);
            parts.push((h, p));
            rest = r;
        }
        parts
            .into_par_iter()
            .for_each_init(Vec::new, |buf, (h, out)| {
                out.copy_from_slice(adj.neighbors(NodeId::new(h), buf).expect("a list"));
            });
        Self {
            name: format!("resident-{t}"),
            base,
            slot: Self::slots(index.nodes(), &hubs),
            hubs,
            kind: Kind::Resident { offsets, targets },
        }
    }

    /// Bytes the arm holds beside the compressed adjacency: chunk records and their
    /// small indexes, or raw lists.
    pub fn extra_bytes(&self) -> (u64, u64) {
        match &self.kind {
            Kind::Base => (0, 0),
            Kind::Chunked { hubs, .. } => (
                hubs.iter().map(|h| h.data.len() as u64).sum(),
                hubs.iter().map(|h| 4 * h.heads.len() as u64).sum(),
            ),
            Kind::Resident { targets, .. } => (4 * targets.len() as u64, 0),
        }
    }

    #[inline]
    pub fn hub(&self, v: u32) -> Option<usize> {
        match self.slot.get(v as usize) {
            Some(&s) if s != u32::MAX => Some(s as usize),
            _ => None,
        }
    }

    /// Entries `from..to` of hub `h` (its rank), decoded into `buf` or borrowed.
    pub fn hub_part<'r>(
        &'r self,
        buf: &'r mut Vec<u32>,
        h: usize,
        from: usize,
        to: usize,
    ) -> &'r [u32] {
        match &self.kind {
            Kind::Base => unreachable!("base has no hubs"),
            Kind::Resident { offsets, targets } => {
                let at = offsets[h] as usize;
                &targets[at + from..at + to]
            }
            Kind::Chunked { c, hubs } => {
                let ch = &hubs[h];
                let adj = ch.adjacency();
                let (first, last) = (from / c, to.div_ceil(*c));
                let start = first * c;
                let end = (last * c).min(adj.index().entries() as usize);
                buf.clear();
                buf.reserve(end - start);
                // SAFETY: any bits are a valid u32; the decodes below write every
                // entry that is read (`decode_lists` all, a prefix its first entries).
                unsafe { buf.set_len(end - start) };
                let k = last - first;
                if k == 1 {
                    // Within one chunk, decode it only as far as the part goes, as a
                    // reader of chunked records would.
                    cadj_prefix(&adj, first, to - start, buf);
                } else if k < PAR_CHUNKS || rayon::current_num_threads() == 1 {
                    adj.decode_lists(first as u32..last as u32, &mut buf[..])
                        .expect("chunks");
                } else {
                    let pieces = k.min(4 * rayon::current_num_threads());
                    let mut jobs = Vec::with_capacity(pieces);
                    let mut rest = &mut buf[..];
                    let mut j = first;
                    for p in 0..pieces {
                        let next = first + k * (p + 1) / pieces;
                        let len = (next * c).min(end) - j * c;
                        let (out, r) = rest.split_at_mut(len);
                        jobs.push((j as u32..next as u32, out));
                        rest = r;
                        j = next;
                    }
                    jobs.into_par_iter().for_each(|(nodes, out)| {
                        adj.decode_lists(nodes, out).expect("chunks");
                    });
                }
                &buf[from - start..to - start]
            }
        }
    }

    fn degree_of(&self, v: u32) -> usize {
        self.base.degree(v) as usize
    }

    /// The runs of non-hub nodes of `nodes` and its hubs, in order.
    fn segments(&self, nodes: Range<u32>) -> Vec<Seg> {
        let lo = self.hubs.partition_point(|&h| h < nodes.start);
        let hi = self.hubs.partition_point(|&h| h < nodes.end);
        let mut out = Vec::with_capacity(2 * (hi - lo) + 1);
        let mut at = nodes.start;
        for &h in &self.hubs[lo..hi] {
            if at < h {
                out.push(Seg::Run(at..h));
            }
            out.push(Seg::Hub(h));
            at = h + 1;
        }
        if at < nodes.end {
            out.push(Seg::Run(at..nodes.end));
        }
        out
    }
}

enum Seg {
    Run(Range<u32>),
    Hub(u32),
}

// SAFETY: every list handed out is a list of the product source (checked there), or the
// same list held raw or re-encoded from it at build; their targets are below `nodes()`.
unsafe impl Source for Arm<'_> {
    type Reader = ArmReader;

    fn nodes(&self) -> u32 {
        self.base.nodes()
    }
    fn entries(&self) -> u64 {
        self.base.entries()
    }
    fn entry_offset(&self, v: u32) -> u64 {
        self.base.entry_offset(v)
    }
    fn degree(&self, v: u32) -> u32 {
        self.base.degree(v)
    }
    fn degrees(&self, nodes: Range<u32>, f: impl FnMut(u32, u32)) {
        self.base.degrees(nodes, f);
    }
    fn reader(&self, memory: &Memory, batch: usize, lists: usize) -> Result<ArmReader, Error> {
        Ok(ArmReader {
            inner: self.base.reader(memory, batch, lists)?,
            buf: Vec::new(),
        })
    }
    fn list_bytes(&self, entries: u64, part: u64, batch: usize) -> u64 {
        self.base.list_bytes(entries, part, batch)
    }
    fn begin_task(&self, r: &mut ArmReader, nodes: Range<u32>) {
        self.base.begin_task(&mut r.inner, nodes);
    }
    fn scan(
        &self,
        r: &mut ArmReader,
        nodes: Range<u32>,
        filter: impl Fn(u32) -> bool,
        mut f: impl FnMut(u32, u64, &[u32]),
    ) -> Result<(), Error> {
        for seg in self.segments(nodes) {
            match seg {
                Seg::Run(run) => self.base.scan(&mut r.inner, run, &filter, &mut f)?,
                Seg::Hub(v) if filter(v) => {
                    let h = self.hub(v).expect("a hub");
                    f(
                        v,
                        self.entry_offset(v),
                        self.hub_part(&mut r.buf, h, 0, self.degree_of(v)),
                    );
                }
                Seg::Hub(_) => {}
            }
        }
        Ok(())
    }
    fn scan_prefixes(
        &self,
        r: &mut ArmReader,
        nodes: Range<u32>,
        filter: impl Fn(u32) -> bool,
        len: usize,
        mut f: impl FnMut(u32, u64, &[u32], u32),
    ) -> Result<(), Error> {
        for seg in self.segments(nodes) {
            match seg {
                Seg::Run(run) => {
                    self.base
                        .scan_prefixes(&mut r.inner, run, &filter, len, &mut f)?
                }
                Seg::Hub(v) if filter(v) => {
                    let h = self.hub(v).expect("a hub");
                    let d = self.degree_of(v);
                    let to = if matches!(self.kind, Kind::Resident { .. }) {
                        d
                    } else {
                        len.max(1).min(d)
                    };
                    f(
                        v,
                        self.entry_offset(v),
                        self.hub_part(&mut r.buf, h, 0, to),
                        d as u32,
                    );
                }
                Seg::Hub(_) => {}
            }
        }
        Ok(())
    }
    fn lists(
        &self,
        r: &mut ArmReader,
        nodes: &[u32],
        mut f: impl FnMut(u32, u64, &[u32]),
    ) -> Result<(), Error> {
        let mut i = 0;
        while i < nodes.len() {
            let mut j = i;
            while j < nodes.len() && self.hub(nodes[j]).is_none() {
                j += 1;
            }
            if i < j {
                self.base.lists(&mut r.inner, &nodes[i..j], &mut f)?;
            }
            if j < nodes.len() {
                let v = nodes[j];
                let h = self.hub(v).expect("a hub");
                f(
                    v,
                    self.entry_offset(v),
                    self.hub_part(&mut r.buf, h, 0, self.degree_of(v)),
                );
                j += 1;
            }
            i = j;
        }
        Ok(())
    }
    fn list<'r>(&'r self, r: &'r mut ArmReader, v: u32) -> Result<(u64, &'r [u32]), Error> {
        match self.hub(v) {
            Some(h) => Ok((
                self.entry_offset(v),
                self.hub_part(&mut r.buf, h, 0, self.degree_of(v)),
            )),
            None => self.base.list(&mut r.inner, v),
        }
    }
    fn list_part<'r>(
        &'r self,
        r: &'r mut ArmReader,
        v: u32,
        from: (usize, u32),
        to: usize,
    ) -> Result<&'r [u32], Error> {
        match self.hub(v) {
            Some(h) => Ok(self.hub_part(&mut r.buf, h, from.0, to)),
            None => self.base.list_part(&mut r.inner, v, from, to),
        }
    }
    fn prefetch(&self, nodes: &[u32]) {
        self.base.prefetch(nodes);
    }
    fn idle(&self, r: &mut ArmReader) {
        // The hub buffer stays: freeing it would make the next hub fault its pages in.
        self.base.idle(&mut r.inner);
    }
}

/// |N(a) ∩ N(h)| for a hub `h` (its rank `hr`) and a node `a`, the way each arm allows:
/// base decodes the hub whole and merges; chunked finds each of `a`'s entries by the
/// chunk heads and decodes only the chunks it meets; resident searches the raw list.
pub fn common(
    arm: &Arm<'_>,
    adj: &Adjacency<'_>,
    a: u32,
    h: u32,
    bufs: &mut (Vec<u32>, Vec<u32>),
) -> u64 {
    let (small, big) = bufs;
    let small = adj
        .neighbors(NodeId::new(a), small)
        .expect("a list")
        .to_vec();
    match (&arm.kind, arm.hub(h)) {
        (Kind::Chunked { c, hubs }, Some(hr)) => {
            let ch = &hubs[hr];
            let cadj = ch.adjacency();
            let mut have = usize::MAX;
            let mut n = 0;
            for &x in &small {
                let j = ch.heads.partition_point(|&y| y <= x);
                if j == 0 {
                    continue;
                }
                let j = j - 1;
                if j != have {
                    cadj.neighbors(NodeId::new(j as u32), big).expect("a chunk");
                    have = j;
                }
                let len = cadj.index().degree(NodeId::new(j as u32)) as usize;
                n += u64::from(big[..len].binary_search(&x).is_ok());
            }
            let _ = c;
            n
        }
        (Kind::Resident { offsets, targets }, Some(hr)) => {
            let list = &targets[offsets[hr] as usize..offsets[hr + 1] as usize];
            small
                .iter()
                .filter(|x| list.binary_search(x).is_ok())
                .count() as u64
        }
        _ => {
            let list = adj.neighbors(NodeId::new(h), big).expect("a list");
            let (mut i, mut n) = (0, 0);
            for &x in &small {
                while i < list.len() && list[i] < x {
                    i += 1;
                }
                n += u64::from(i < list.len() && list[i] == x);
            }
            n
        }
    }
}
