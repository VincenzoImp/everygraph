---
id: boldi-2011-llp
title: "Layered Label Propagation: A MultiResolution Coordinate-Free Ordering for Compressing Social Networks"
authors: Paolo Boldi, Marco Rosa, Massimo Santini, Sebastiano Vigna
year: 2011
venue: WWW 2011 (Proceedings of the 20th International Conference on World Wide Web), pp. 587–596
doi: 10.1145/1963405.1963488
arxiv: 1011.5425
record: crossref:10.1145/1963405.1963488
fulltext: https://arxiv.org/abs/1011.5425 (v2, 14 Oct 2011)
local: /home/tux/graphlab/papers/storage/2011-boldi-llp.pdf sha256:d22dc46362d7c94320abddeab399515d3c9e152b5ae735132364565c697f55dd
code: LAW WebGraph (Java, GPL, per §3); Rust port in webgraph-rs (see webgraph-rs-2026), used by m1-09 through webgraph-cli 0.5.0
read: full
read_parts: [§1–9, Algorithm 1, Tables 1–8, Fig. 2 caption, footnotes 7, 20–23]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph, apostolico-2009-bfscompression]
cited_by: [arai-2016-rabbitorder, dhulipala-2016-bp, webgraph-rs-2026, fontana-2024-webgraphrs]
---
**Problem and contract.** Find a node numbering that minimises BV bits per link
(WebGraph) on social networks, which have no URL order. The ordering must be
"coordinate-free": nearly the same result from any start order (§2). Lossless; the graph
is unchanged up to the permutation.

**How it works.** Base clusterer: Absolute Potts Model label propagation (APM, Algorithm
1): a node takes the neighbour label maximising k_i − γ(v_i − k_i), where k_i is the count
among neighbours and v_i the global label volume; random update order per round (§5).
LLP (§6): precompute APM labellings for γ ∈ {0} ∪ {2^−i, i = 0..K}; then iterate: pick γ_k
at random from that set, and re-sort nodes by (old position of the cluster's leader, old
position of the node). Clusters at all resolutions are thus nested into one order. Parallel
by task decomposition over node chunks (§7). Memory: 3n integers plus the graph (§9);
"possible in principle" without the graph in RAM at O(n log n) cost (footnote 21).

**Results, with their conditions.** BV with window 7, no intervalisation, reference
chains ≤ 3 (footnote 20). 2× Xeon X5660, 24 cores, 128 GB (§9). From the natural
(publisher) order, Table 6: LiveJournal 14.35 → 10.95 bits/link (−24%; our arithmetic),
Hollywood 15.20 → 5.17 (−66%), Flickr 13.87 → 8.90 (−36%), Amazon 16.92 → 9.12 (−46%);
web graphs in URL order gain less: uk 2.75 → 1.80 (−35%), indochina 2.19 → 1.68 (−23%),
eu 5.24 → 3.88 (−26%). LLP beats BFS by 25% on average (§9). From a random start (Table
7) results are within ~1–6% of Table 6, which shows coordinate-freedom. Random ids cost
+64% on LiveJournal against natural (23.50 vs 14.35, Table 6; our arithmetic) and 9–10×
on URL-ordered web graphs. Multiresolution beats the best single γ by 3–26% (Table 2).
Average gap cost (mean log2 gap) correlates 0.9681 with bits/link; mean log2 distance
only 0.1742 (§9, Fig. 2). Speed: ~80 M arcs/s per APM iteration, ~0.8 M arcs/s overall
with "typical settings" (§9). No kernel timings. No determinism claim.

Reorder time (our arithmetic, labelled): LiveJournal 79 M arcs at 0.8 M arcs/s ≈ 100 s on
24 cores (2011 Java). m1-09 measured webgraph-cli LLP at 64 s (lj) and 361 s (orkut) on 16
threads of a loaded 7950X (`lab/m1-09-hierarchy-order/results/README.md`, reorder cost
table). Rabbit Order reports ~70 min for LLP on webbase, 1 G edges (arai-2016-rabbitorder,
§IV-B).

**Limits.** Authors: no optimal γ in theory; compression only, BV only; social graphs stay
harder than web graphs (§9). Ours: (a) the update order and γ sequence are random; the
output is deterministic only with a fixed seed and a sequential or schedule-independent
update (the paper does not discuss it; webgraph-rs takes a seed, as m1-09 used). (b) Our
codec gains less than BV from the same order: m1-09 measured LLP −14.8% (lj) and −14.2%
(orkut) codec 0 bits against −24% and −26% BV, because Stream VByte has no
sub-byte gaps and no copy lists. (c) Time grows with the number of γ values; no budget
story. (d) No kernel speed data; Rabbit Order's Fig. 8 shows LLP-ordered PageRank close
to Rabbit's (against random).

**Takeaways for Everygraph.**
- The log-gap rule (§9, correlation 0.968) is now confirmed on our codec at 0.998–1.000
  (m1-09). It justifies a gate in `compact --order` (m2-24): apply a candidate order only
  if its log-gap cost beats the input's. Already in the m2-24 text; no change.
- LLP is a reference arm, not a product order: it needs γ sampling, many label-propagation
  passes and the whole graph in RAM. Our Leiden-DFS order is within 0.3 bits of LLP on lj
  and orkut (m1-09 size table) at seconds after Leiden. Keep LLP in the lab only, through
  webgraph-cli (Apache-2.0 OR MIT), never linked.
- Coordinate-freedom is a test we can copy cheaply: run each candidate order from the input
  and from a random start (m1-09 has the random arm). An order whose result depends on the
  input order hides the input's locality in its score.

**Safe claims and do-not-claim.** Safe: LLP cut BV bits/link by 24% on LiveJournal and
66% on Hollywood against the natural order (Table 6); mean log2 gap correlates 0.968 with
BV bits/link across their graphs and orders (§9). Do not claim: kernel speed-ups from LLP
(none measured here); that LLP is deterministic; that its BV gain carries over to a
byte-aligned codec (m1-09 shows about 60% of it).

**Citation leads.** Chierichetti et al. KDD 2009 (shingles, MLogA/MLogGapA); Safro and
Temkin 2010 (multiscale MLogA); Raghavan et al. 2007 (label propagation); Boldi, Santini,
Vigna 2009 "Permuting web and social graphs" (Gray order). Citers: BP (KDD 2016), Rabbit
Order, webgraph-rs.

**Decision proposed.** monitor: keep as the lab reference arm (webgraph-cli); no product
work. The log-gap gate it supports is already planned in m2-24.
