---
id: besta-2018-loggraph
title: "Log(Graph): A Near-Optimal High-Performance Graph Representation"
authors: Maciej Besta, Dimitri Stanojevic, Tijana Zivic, Jagpreet Singh, Maurice Hoerold, Torsten Hoefler
year: 2018
venue: PACT 2018 (27th Int. Conf. on Parallel Architectures and Compilation Techniques), pp. 1–13
doi: 10.1145/3243176.3243198
arxiv: 2010.15879
record: crossref:10.1145/3243176.3243198; arxiv:2010.15879 (journal_ref PACT'18)
fulltext: https://arxiv.org/abs/2010.15879 (v1, full version)
local: /home/tux/graphlab/papers/storage/2018-besta-loggraph.pdf sha256:bc008791ac991c3073b4062fae48f05b82b46af995d9dcdc40497477a5529408
code: http://spcl.inf.ethz.ch/Research/Performance/LogGraph (not fetched)
read: partial
read_parts: [abstract, §1, §2 (Table 1), §3.1–3.8 incl. Listings 1–2, §4.1–4.5, §5.1–5.3.1, §5.6, §6, §7.1–7.6 text and key-insight paragraphs, §8.1–8.3 opening; figures 6–15 not read value by value; Appendix §10 not read]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph, shun-2015-ligraplus]
cited_by: [versari-2021-zuckerli]
---
**Problem and contract.** Shrink the adjacency array (offsets O, adjacency A, weights) toward
storage lower bounds while keeping decode cheap, for GAPBS kernels (BFS, PR, SSSP, BC, CC,
TC) on shared and distributed memory.

**How it works.** Three families (§2, Fig. 2).
- Fine elements (§3): fixed-width ids, ⌈log n⌉ bits globally (LG-g) or ⌈log max(Nv)⌉ per list
  (LG-l, width stored next to the offset); "fixed-size gap encoding" codes all gaps of a list
  with the width of its largest gap (LG-l-gap, §3.7). An edge is read with one load and
  `bextr` (Listing 2). A greedy relabeling (Listing 1) lowers per-list maxima.
- Offsets (§4): O as a bit vector over blocks of A with select; succinct bvSD (Elias–Fano),
  bvEN, and plain/interleaved vectors via sdsl-lite.
- Adjacency (§5): permuter + transformer model. RB (recursive bisection + varint gaps), BRB
  (binary hierarchical labels), DMf/DMd (degree-descending relabel, then varint labels or
  varint differences, §5.6).

**Results, with their conditions.** Piz Daint XC40/XC50 and a 2×Xeon E5-2667 v3 node; SNAP,
KONECT, DIMACS, WebGraph datasets and Kronecker graphs (§7.1). Results are in figures read
only through the text.
- Fine elements: 20–35 % smaller than a 32-bit adjacency array, at GAPBS speed or faster
  (§1, §7.2.2); LG-l-gap ≈35 % below LG-l; relabeling adds 1–4 % (ork 0.614 → 0.604 GB, §7.2.4).
- Offsets: succinct vectors cut O by >90 % and match offset arrays for T ≥ 4 threads; bvSD
  fastest for T ≤ 4 among vectors; zlib 20 % smaller but orders of magnitude slower (§7.3.6–8).
- Adjacency: DMd "closely matches WebGraph" in size on tw, fr, ljm; up to 2× slower than raw
  for BFS/PR and >3× faster than a C++ proof-of-concept of WebGraph (§7.4.3, §7.5.1).
Counted: kernel time with warm-up excluded (first 1 %). Left out in what was read: absolute
bits/edge per graph in text, the WebGraph parameters and orders used, and decode cost alone.

**Limits.** The authors: BRB is 2–2.5× slower to resolve Nv (§7.4.2). Ours: "20–35 % below a
32-bit array" means roughly 21–26 bits/entry, above codec 0's 16–18. The WebGraph speed
baseline is the authors' own C++ re-implementation. The DMd-matches-WebGraph size claim
conflicts with Zuckerli's reading of the same table ("does not achieve better compression
ratios", versari-2021-zuckerli §4.4, Appendix A); we cannot settle it without the figure values.

**Takeaways for Everygraph.**
- Codec 0: no change. Fixed-width per-list packing is a census candidate already (m1-16
  "bit packing"); Log(Graph) gives no number that beats byte codes on size.
- Offsets: confirms Elias–Fano offsets cost nothing in parallel kernels (T ≥ 4). Everygraph's
  two EF sequences are in line; a single-thread point-query cost remains (Log(Graph) saw bvSD
  slower than plain arrays only at low T). Cheapest test: random offset lookups, EF against a
  plain u64 array, 1 and 16 threads (part of the m2-03 point-query trigger in ADR 0004).
- Degree-descending relabel (DM) is a cheap order to add to the m1-16 census orders.

**Safe claims and do-not-claim.** Safe: "Log(Graph) reports 20–35 % storage reduction over
a 32-bit adjacency array with GAPBS-level speed by fixed-width ids (Besta et al. 2018, §7.2)";
"succinct offset vectors match offset arrays at ≥4 threads (§7.3.8)". Do not claim: that
Log(Graph) matches WebGraph's compression (disputed; figure-only), or any bits/edge value.

**Citation leads.** Blandford et al. SODA 2003 (RB); sdsl-lite; Besta–Hoefler compression
survey (carded); Log(Graph) code.

**Decision proposed.** monitor; add DM (degree-descending) order to the m1-16 census as a cheap
extra order.
