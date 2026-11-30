---
id: benocci-2026-annindex
title: Lossless Compression of Proximity Graph Indexes for Efficient Approximate Nearest Neighbors Search
authors: Francesco Benocci, Leonard Dahlmann, Francesco Gargiulo, Tobias Heuer, Silvio Martinico, Franco Maria Nardini, Cosimo Rulli, Rossano Venturini
year: 2026
venue: CIKM 2026 (35th ACM Int. Conf. on Information and Knowledge Management), pp. 8153–8161
doi: 10.1145/3799682.3840116
arxiv: 2610.37176
record: crossref:10.1145/3799682.3840116; arxiv:2610.37176 (v2, journal_ref CIKM '26)
fulltext: https://arxiv.org/abs/2610.37176 (v2, 2 Nov 2026; CC BY 4.0)
local: /home/tux/graphlab/sota-2026-11-26/papers/compression/2026-annindex-compression.pdf sha256:7647d6e04d8592b6b1c36d04ed15c40c6fddbe31d48b498587d64fa36874f79b
code: promised in kANNolo (Rust); not released at the time of reading
read: full
read_parts: [§1–5, Tables 1–2, Fig. 1–5 captions and text]
retrieved: 2026-11-30
area: r5-storage
cites: [lemire-2018-streamvbyte, boldi-2004-webgraph]
cited_by: []
---
**Problem and contract.** Compress the edges of HNSW graphs (degree cap 2M = 64, mean 30–50)
losslessly, with decode on the fly during each query, at no latency cost. Search results must
equal the uncompressed index at the same recall.

**How it works.** (1) Reorder nodes offline with EGB (recursive bisection, Rust) or KaMinPar;
store the inverse permutation bit-packed. (2) Sort each list, gap-code it, code it with Stream
VByte per list. (3) Offsets in Elias–Fano. Decoding goes into small stack buffers (§3).
Reference coding is ruled out by an upper bound: on eBayProducts7M a list of 49.9 edges shares
5.2 with its best reference; the ideal saving is 8.8 % overall (§3).

**Results, with their conditions.** Xeon Silver 4314 2.4 GHz; Rust nightly in kANNolo; M = 32;
latency of the fastest setting reaching Accuracy@10 ∈ {90, 94, 98} (§4). Bits/edge include all
HNSW levels, offsets and, when used, the permutation.
- Table 2, bits/edge (Plain ≈33.3–34.1): Stream VByte 16.1–19.4 (1.7–2.1×); Zeta 14.6–18.7;
  Elias–Fano 20.7–23.9; Bitpacker 20.2–24.1.
- Latency: Stream VByte equal to or faster than Plain on 3 of 4 datasets (e.g. eBay 177 vs 185
  µs at 90 %) and +5 % on Sift1M (58 vs 55 µs); Zeta up to +27 % (Sift1M) and +14 % (eBay);
  EF slowest everywhere.
- Gap entropy after EGB: 16.02 and 14.99 bits (Fig. 3); Stream VByte is < 1 bit/edge above Zeta
  (Fig. 5). Reordering costs 3.5–30 % of build time.
- Production at eBay: 44.3 % smaller graph, no latency loss (§1).
Counted: end-to-end query latency (distance computations dominate). Left out: thread count of
queries (not stated in what was read), decode time alone, cold cache.

**Limits.** The authors: HNSW only; low-degree graphs. Ours: query time is dominated by vector
distances, so a decode cost can hide; degree is bounded (no hubs); gaps after reordering are
spread (≈15–16 bits entropy), close to Everygraph's unordered social graphs.

**Takeaways for Everygraph.**
- Codec 0 (m2-03): the most direct external evidence for Everygraph's choice at short lists.
  On lists of 30–50 sorted ids, per-list Stream VByte gaps + EF offsets gave the best size/speed
  point, and bit-oriented Zeta saved only 4–10 % at up to 27 % latency cost. Same structure as
  codec 0 (EF offsets, per-list Stream VByte).
- Compact tier (m1-16): reference copying is near useless for such lists (8.8 % ceiling); the
  census can skip BV-style references for unordered social graphs and focus on entropy coding.
- Cheapest test: none new; cite in m2-03 as external support.
- Rust code will be in kANNolo; licence unknown yet.

**Safe claims and do-not-claim.** Safe: "on HNSW graphs with 30–50 edges per node, per-list
Stream VByte on reordered gaps reaches 16–19 bits/edge including offsets, with query latency
equal to uncompressed on 3 of 4 datasets (Benocci et al. 2026, Table 2)". Do not claim: decode
speed of Stream VByte alone, results for hub-heavy graphs, or that Zeta is always slower.

**Citation leads.** Severo et al., lossless compression of vector ids (arXiv 2501.10479); Coleman
et al. graph reordering for ANN (NeurIPS 2022); EGB (Mackenzie et al.); KaMinPar; kANNolo
(ECIR 2025); GINGER (arXiv 2611.08306).

**Decision proposed.** adopt as evidence for codec 0 (no code change).
