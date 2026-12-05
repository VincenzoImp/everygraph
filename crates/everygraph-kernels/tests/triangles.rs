// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Triangles and clustering coefficients (#51) on generated graphs of every family of
//! the oracle, with kept loops and without, on raw arrays and on the compressed format,
//! at 1, 3 and 16 threads, all with the same bits:
//!
//! - **Oracle.** Per-node triangles, clustering and transitivity equal the oracle's
//!   reference, under a random permutation of the ids too (degree order could hide an id
//!   order bug). The directed clustering equals a count of arcs among each node's
//!   neighbours, pair by pair.
//! - **Certificate.** The per-node counts add up to three times the total, and each
//!   node's count equals the edges among its neighbours, found by a merge of their
//!   lists.
//! - **Adding an edge** `{a, b}` (R4) adds exactly the common neighbours `c` of `a` and
//!   `b`: one triangle to each of them, `c` to `a`, to `b` and to the total.

#![forbid(unsafe_code)]
#![allow(clippy::disallowed_methods, clippy::cast_possible_truncation)]

use std::collections::BTreeSet;
use std::num::NonZeroUsize;

use everygraph_core::{Memory, par};
use everygraph_format::adjacency::{Adjacency, AdjacencyIndex, encode};
use everygraph_kernels::edge_map::{Compressed, Plan, Raw, Settings, Source};
use everygraph_kernels::triangles::{directed_clustering, triangles};
use everygraph_oracle::projection::Projection;
use everygraph_oracle::reference;
use everygraph_oracle::rng::SplitMix64;
use everygraph_oracle::strategies::{arb_graph, arb_undirected_graph};
use proptest::prelude::*;

mod support;

/// Sorted lists, a kept loop as the node's own entry.
#[derive(Clone, Debug, PartialEq)]
struct Lists {
    offsets: Vec<u64>,
    targets: Vec<u32>,
}

impl Lists {
    fn n(&self) -> u32 {
        self.offsets.len() as u32 - 1
    }

    fn list(&self, v: u32) -> &[u32] {
        &self.targets[self.offsets[v as usize] as usize..self.offsets[v as usize + 1] as usize]
    }

    fn from_lists(lists: impl Iterator<Item = Vec<u32>>) -> Self {
        let mut out = Self {
            offsets: vec![0],
            targets: Vec::new(),
        };
        for mut l in lists {
            l.sort_unstable();
            l.dedup();
            out.targets.extend(l);
            out.offsets.push(out.targets.len() as u64);
        }
        out
    }

    fn of(l: &support::Lists) -> Self {
        Self {
            offsets: l.offsets.clone(),
            targets: l.targets.clone(),
        }
    }

    /// Node `v` becomes `to[v]`.
    fn relabel(&self, to: &[u32]) -> Self {
        let mut from = vec![0; to.len()];
        for (v, &t) in to.iter().enumerate() {
            from[t as usize] = v as u32;
        }
        Self::from_lists(
            from.iter()
                .map(|&v| self.list(v).iter().map(|&u| to[u as usize]).collect()),
        )
    }

    /// The same with the pair `{a, b}`.
    fn with_edge(&self, a: u32, b: u32) -> Self {
        Self::from_lists((0..self.n()).map(|v| {
            let mut l = self.list(v).to_vec();
            if v == a {
                l.push(b);
            }
            if v == b {
                l.push(a);
            }
            l
        }))
    }

    /// Neighbours other than `v`.
    fn others(&self, v: u32) -> Vec<u32> {
        self.list(v).iter().copied().filter(|&u| u != v).collect()
    }
}

/// What the kernel gives, by its bits where they are reals.
#[derive(Clone, Debug, PartialEq)]
struct Got {
    triangles: Vec<u64>,
    clustering: Vec<u64>,
    total: u64,
    transitivity: u64,
}

fn run<S: Source>(source: &S, threads: usize, chunk: u64) -> Got {
    let memory = Memory::unlimited();
    let settings = Settings {
        chunk_entries: chunk,
        ..Settings::default()
    };
    let t = par::with_threads(NonZeroUsize::new(threads).unwrap(), || {
        Plan::with(source, &memory, settings, |p| {
            triangles(&p, &memory, settings)
        })
    })
    .unwrap()
    .unwrap();
    Got {
        triangles: t.triangles.iter().copied().collect(),
        clustering: t.clustering.iter().map(|x| x.to_bits()).collect(),
        total: t.total,
        transitivity: t.transitivity.to_bits(),
    }
}

/// The kernel on raw arrays and compressed, at 1, 3 and 16 threads and two chunkings:
/// all four the same.
fn count(l: &Lists) -> Got {
    let raw = Raw::new(&l.offsets, &l.targets).unwrap();
    let first = run(&raw, 1, 1 << 16);
    let encoded = encode(&l.offsets, &l.targets).unwrap();
    let index = AdjacencyIndex::parse(&encoded.index).unwrap();
    let compressed = Compressed::new(Adjacency::new(&index, &encoded.data).unwrap());
    assert_eq!(run(&raw, 16, 64), first);
    assert_eq!(run(&compressed, 3, 1 << 16), first);
    assert_eq!(run(&compressed, 1, 64), first);
    first
}

/// The certificate: `Σ T = 3 total`, and `T(v)` is the edges among `v`'s neighbours.
fn certify(l: &Lists, got: &Got) {
    assert_eq!(got.triangles.iter().sum::<u64>(), 3 * got.total);
    for v in 0..l.n() {
        let near = l.others(v);
        let mut joined = 0;
        for &u in &near {
            let theirs = l.others(u);
            joined += near
                .iter()
                .filter(|w| theirs.binary_search(w).is_ok())
                .count() as u64;
        }
        assert_eq!(got.triangles[v as usize], joined / 2, "node {v}");
    }
}

fn permutation(n: u32, seed: u64) -> Vec<u32> {
    let mut rng = SplitMix64::new(seed);
    let mut to: Vec<u32> = (0..n).collect();
    for i in (1..to.len()).rev() {
        to.swap(i, rng.below(i as u64 + 1) as usize);
    }
    to
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn counts_match_the_oracle_under_a_permutation(g in arb_undirected_graph(60), seed: u64) {
        let p = Projection::new(&g);
        let l = Lists::of(&support::with_loops(&p.undirected, &p));
        let got = count(&l);
        let want: Vec<u64> = reference::triangles(&p.undirected);
        prop_assert_eq!(&got.triangles, &want);
        let clustering: Vec<u64> =
            reference::clustering(&p.undirected).iter().map(|x| x.to_bits()).collect();
        prop_assert_eq!(&got.clustering, &clustering);
        prop_assert_eq!(got.transitivity, reference::transitivity(&p.undirected).to_bits());
        certify(&l, &got);
        // Under a permutation, every value moves with its node.
        let to = permutation(l.n(), seed);
        let moved = count(&l.relabel(&to));
        for v in 0..l.n() as usize {
            let t = to[v] as usize;
            prop_assert_eq!(moved.triangles[t], got.triangles[v]);
            prop_assert_eq!(moved.clustering[t], got.clustering[v]);
        }
        prop_assert_eq!((moved.total, moved.transitivity), (got.total, got.transitivity));
    }

    #[test]
    fn an_edge_adds_its_common_neighbours(g in arb_undirected_graph(60), seed: u64) {
        let p = Projection::new(&g);
        let l = Lists::of(&support::with_loops(&p.undirected, &p));
        let n = l.n();
        prop_assume!(n >= 2);
        let mut rng = SplitMix64::new(seed);
        let (a, b) = (rng.below(n.into()) as u32, rng.below(n.into()) as u32);
        prop_assume!(a != b && !l.list(a).contains(&b));
        let before = count(&l);
        let after = count(&l.with_edge(a, b));
        let (na, nb) = (l.others(a), l.others(b));
        let common: BTreeSet<u32> = na.iter().copied().filter(|u| nb.contains(u)).collect();
        let c = common.len() as u64;
        for v in 0..n {
            let added = if v == a || v == b { c } else { u64::from(common.contains(&v)) };
            prop_assert_eq!(after.triangles[v as usize], before.triangles[v as usize] + added);
        }
        prop_assert_eq!(after.total, before.total + c);
    }

    #[test]
    fn directed_clustering_counts_the_arcs_among_neighbours(g in arb_graph(60)) {
        let p = Projection::new(&g);
        prop_assume!(p.directed);
        let out = support::with_loops(&p.out, &p);
        let (io, it) = support::in_lists(&out.offsets, &out.targets);
        let out = Lists::of(&out);
        let inn = Lists { offsets: io, targets: it };
        let arcs: BTreeSet<(u32, u32)> = (0..out.n())
            .flat_map(|v| out.list(v).iter().map(move |&u| (v, u)))
            .collect();
        let want: Vec<u64> = (0..out.n())
            .map(|v| {
                let near: BTreeSet<u32> =
                    out.others(v).into_iter().chain(inn.others(v)).collect();
                let k = near.len() as u64;
                let among = near
                    .iter()
                    .flat_map(|&a| near.iter().map(move |&b| (a, b)))
                    .filter(|&(a, b)| a != b && arcs.contains(&(a, b)))
                    .count() as u64;
                let c = if k < 2 { 0.0 } else { among as f64 / (k * (k - 1)) as f64 };
                c.to_bits()
            })
            .collect();
        let memory = Memory::unlimited();
        let (ro, ri) = (
            Raw::new(&out.offsets, &out.targets).unwrap(),
            Raw::new(&inn.offsets, &inn.targets).unwrap(),
        );
        for threads in [1, 3, 16] {
            let settings = Settings { chunk_entries: 64, ..Settings::default() };
            let got = par::with_threads(NonZeroUsize::new(threads).unwrap(), || {
                Plan::with_pair(&ro, &ri, &memory, settings, |po, pi| {
                    directed_clustering(&po, &pi, &memory, settings)
                })
            })
            .unwrap()
            .unwrap()
            .unwrap();
            let got: Vec<u64> = got.iter().map(|x| x.to_bits()).collect();
            prop_assert_eq!(&got, &want);
        }
    }
}
