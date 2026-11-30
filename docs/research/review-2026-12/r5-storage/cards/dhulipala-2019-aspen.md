---
id: dhulipala-2019-aspen
title: Low-Latency Graph Streaming Using Compressed Purely-Functional Trees
authors: Laxman Dhulipala, Guy E. Blelloch, Julian Shun
year: 2019
venue: PLDI 2019, 918–934
doi: 10.1145/3314221.3314598
arxiv: 1904.08380
record: crossref:10.1145/3314221.3314598
fulltext: https://arxiv.org/abs/1904.08380 (full version v1)
local: /home/tux/graphlab/papers/storage/2019-dhulipala-aspen.pdf sha256:bc0454b9ca55954b587c8dfbf3d9374edea2c11e34f9c1e95ccd49b863774d2b
code: https://github.com/ldhulipala/aspen (not read)
read: full
read_parts: [§1–9, Tables 1–15, Figs. 1–5, App. 10.4–10.5; App. 10.1–10.3 proofs skimmed]
retrieved: 2026-11-30
area: r5-storage
cites: [shun-2015-ligraplus, besta-2018-loggraph]
cited_by: [pandey-2021-terrace, dhulipala-2022-pactrees, wheatman-2024-cpma, wheatman-2024-byo]
---
**Problem and contract.** An in-memory graph that accepts a stream of edge batches while
queries run on consistent snapshots. Purely functional: an update returns a new version;
one writer, many readers, strict serializability (§6). Unweighted, symmetrized graphs.

**How it works.** Tree of trees: a vertex tree (PAM weight-balanced tree) whose values are
per-vertex edge trees (§5). Edge trees are C-trees (§3.1): an element is a *head* if
hash(e) mod b = 0; each head carries the following non-heads as a chunk (its tail); a
prefix holds elements before the first head. Chunks are difference-coded with byte codes
(§3.2). Expected chunk size b = 2^8 (Table 5). Batch insert: sort, build per-source trees,
union into the old trees (§5). Global kernels first build a *flat snapshot*: an array of n
pointers to edge trees (§5.1). Pool allocator and reference-counting GC (§6).

**Results, with their conditions.** 72-core 4-socket Xeon E7-8867 v4, 1 TB, 144 threads,
g++ 7.3 (§7).
- Space (Table 9): Aspen 0.582 GB on LJ vs Ligra+ 0.246 (2.4×); Twitter 9.42 vs 5.1
  (1.85×); ClueWeb, Hyperlink2014/2012 exactly 2.0×. Abstract: 1.8–2.3× more than Ligra+.
- Compression inside chunks saves 1.2–2.3× over raw chunks (Table 2); C-trees with
  difference coding are 2.5–2.8× *faster* than uncompressed trees for BFS (Table 13).
- Speed against static compressed Ligra+ (Tables 14–15): global kernels 1.51× slower on
  average (1.2–2.19×); local kernels 1.45× slower.
- Flat snapshot costs 15–24% of a BFS and pays back within one run (Table 6).
- Updates: 105–442 M edges/s for 2 B-edge batches (Table 8); single updates 11–78 K/s with
  latency ≤ 86 µs (Table 7).
Counted: warm in-memory kernel time; the batch sort is included in update times (§7.4).
Left out: build time from disk; any persistence (none exists); ordering of inputs (not
relabelled; web graphs keep their crawl order, which helps difference coding).

**Limits.** Authors: no weights in the release; vertex tree not compressed. Ours: Aspen is
memory-only and has no file format; its framework differs from Ligra+'s (compiler,
scheduler), and BYO later measured compressed Aspen at 1.44× slower than CSR inside one
framework (BYO Table 5).

**Takeaways for Everygraph.**
- (c) A fully dynamic compressed structure cost about 2× the bytes and about 1.5× the
  time of the static compressed CSR it was compared with (Tables 9, 14, 15). Byte-codes on
  both sides, so the comparison isolates the structure. This is direct support for a static
  compressed base plus small runs, as long as runs stay few and compacted (m9-04).
- Flat snapshot = the same move as Everygraph's merged `Source`: pay O(n) once, then
  index by vertex. Its measured cost (15–24% of one BFS, Table 6) bounds what a
  per-query merge setup may cost.
- Determinism: heads depend only on the element and the hash (§3.1), so chunk boundaries
  are history-independent; the weight-balanced tree above them is not. A file format that
  wants byte-identical merges must not serialize such trees; it should serialize sorted
  lists. (a), (b): says nothing.

**Safe claims and do-not-claim.** Safe: "Aspen's compressed functional trees used 1.8–2.4×
the memory of Ligra+ and ran global kernels 1.2–2.2× slower on the same machine (Tables 9,
14, 15)." Do not claim that functional trees are 'competitive with static' without the
1.5× figure; do not cite Aspen's speedups over Stinger or LLAMA as container effects (BYO §2
shows framework effects are as large).

**Citation leads.** LLAMA (ICDE 2015, multiversioned CSR snapshots: closest to base +
delta); GraphOne (FAST 2019, edge log + adjacency, durable); Blandford–Blelloch compact
ordered sets (SODA 2004).

**Decision proposed.** reject as a store; adopt Tables 9/14/15 as evidence for the static
base, and the flat-snapshot cost as a bound for the m9-04 merged source.
