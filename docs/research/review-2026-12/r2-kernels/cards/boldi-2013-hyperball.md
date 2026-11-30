---
id: boldi-2013-hyperball
title: In-Core Computation of Geometric Centralities with HyperBall: A Hundred Billion Nodes and Beyond
authors: Paolo Boldi, Sebastiano Vigna
year: 2013
venue: ICDM Workshops 2013 (not Internet Mathematics)
doi: 10.1109/ICDMW.2013.10
arxiv: 1308.2144
record: crossref:10.1109/icdmw.2013.10
local: /home/tux/graphlab/papers/approx-rust/2013-boldi-hyperball.pdf sha256:4f28187dc175af6ed1f3dc09592c2bb436989c22f82aca9b39919918264e624c
code: webgraph-rs algo/src/distances/hyperball.rs @ e143cbc8f08e7f2e2fa3d604544e159c2bb674f9 (MIT OR Apache-2.0)
read: full
read_parts: [§I–IX, Algs. 1–2, Tables I–III, Fig. 1; hyperball.rs:1–130, 200–460] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [cohen-2014-ads-hip]
cited_by: [inariba-2017-rrb]
---
**Problem and contract.** Approximate ball sizes for all nodes and from them closeness, Lin, harmonic and discounted centralities; RSD per counter ≤ 1.06/√p; no proven bound on differences of balls.

**How it works.** One HyperLogLog counter per node; B(x, t+1) = ∪ B(y, t) ∪ {x} by register max; a Jacobi double buffer; per-node f64 sums; run until no counter changes. About 16 B per node at p = 16; compressed memory-mapped graph. webgraph-rs: ping-pong arrays or a disk spill store; systolic mode (transpose, only changed nodes after 3/4 stable).

**Results, with their conditions.** Kronecker 177 K nodes / 1.98 G arcs, p = 64: 23 s per iteration on a 32-core Opteron (Table I). ClueWeb09 (4.78 G nodes, 7.94 G arcs), 40 × E7-4870, about 200 iterations: p = 16 73 GiB 96 min; p = 64 234 GiB 141 min (Table III). Wikipedia, 100 runs: harmonic/closeness error close to the single-counter RSD (Fig. 1).

**Limits.** No error bound for harmonic or closeness; iterations = diameter; systolic mode makes access random; RRB (inariba-2017-rrb, read in full) asserts that HyperBall's centrality estimates are biased but shows no measurement; it gives an unbiased in-RAM alternative with a proven bound (T17).

**Takeaways for Everygraph.** #52's choice holds: register max-union is order-free, so with a double buffer, stop-on-stabilization and per-node sums in hop order the result is bit-identical across threads and regimes; one sequential scan per iteration fits semi-external runs; Oasis-style destination partitions handle counters over budget. No catalog ships it (catalogs.md). webgraph-rs is a permissive Rust reference.

**Safe claims and do-not-claim.** Safe: "the RSD bound holds per ball size." Do not claim harmonic centrality within 1.04/√m.

**Citation leads.** HyperANF (WWW'11); UltraLogLog; Akiba–Yano KDD'16; RRB (AAAI'17); GPU HyperBall (arXiv 2604.08374).

**Decision proposed.** adopt as #52 plans (after 0.1 under the no-approximation rule).
