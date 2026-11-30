---
id: dubuisson-2026-copypredict
title: "Copy, Predict, Code the Rest: Lossless Graph Compression with Decoder-Side Neighbor Prediction"
authors: Jimmy Dubuisson
year: 2026
venue: arXiv preprint (cs.SI), v3 of 23 Nov 2026
arxiv: 2605.21510
record: arxiv:2605.21510 (no journal_ref, no DOI)
fulltext: https://arxiv.org/abs/2605.21510 (v3)
local: /home/tux/graphlab/sota-2026-11-26/papers/compression/2026-dubuisson-v2.pdf sha256:0f841f6f9211b8a9c97177cc0841731ea19b4112f7c3e0fdfefbec66bcb65804 (the file is named v2 but its stamp reads arXiv:2605.21510v3, 23 Nov 2026); v1 at /home/tux/graphlab/papers/storage/2026-dubuisson-copypredict.pdf not compared
code: https://github.com/jimbotonic/Adjacently.jl @ ef2432e2f99eb18913c1aa04f0fc5dd9d00593e4 (Julia; cited in ref [9]; not cloned, licence not checked)
read: partial
read_parts: [abstract, §1, §2, §3 (CG streams, Table 2, worked example; CS summary), §4 candidate generators (Table 3, first part), §5.1 accounting and baselines, §5.2–5.5 (Tables 7–11 text), §6 conclusion paragraphs; appendices not read]
retrieved: 2026-11-30
area: r5-storage
cites: [versari-2021-zuckerli, boldi-2004-webgraph]
cited_by: []
---
**Problem and contract.** The smallest lossless file for a directed graph, with exact decode.
Three native coders: CB (candidate-bit, sequential only), CG (reference coder, faster), CS-RA
and CG-RA (indexed, per-list queries). A "portfolio" tries several vertex orders (community/LLP,
BP, spectral cluster) and both storage directions, and keeps the smallest file (§1, §3).

**How it works.** Rows are coded as: copy from an earlier row; predict further targets from the
already decoded graph (reciprocal links, neighbours of in-neighbours; Table 3) and code each
proposal's presence with an adaptive mixed probability; code the rest with a popularity-aware
model. A 32-bit range coder with hybrid tokens (K = 5, 150 symbols, 100 contexts) and adaptive
counts serves CG and CS (§3). Models learn online and reset at chunk restarts.

**Results, with their conditions.** AMD EPYC 9655P, 16 cores exposed, one application thread
for the native coders; Julia; warm runs (§5.1).
- Size: on 17 count-matched non-development inputs the selected file is 1.7–58.7 % smaller than
  the best of WebGraph, Zuckerli and published HyperFast (§1, Table 7); uk-2002 1.175 bpe vs
  Zuckerli 1.303. The 17 graphs were reused across development rounds; the author states they
  are not an independent test set (§1).
- Decode: CG takes 2.8–6.1× Zuckerli archive time and 1.8–4.1× WebGraph on 8 large inputs
  (Table 9). CB decodes uk-2002 (292 M arcs) in 407 s (≈0.7 M arcs/s, our division) and enwiki
  in 6,355 s (Table 10).
- Random access: CS-RA cold queries 0.8–107 ms per list (median 9.2 ms) against WebGraph
  0.38–7.01 µs; median ratio ≈8,900×; CS-RA failed with a stack overflow on enwiki (§5.5).
Counted: bytes of the selected file; baselines run only on the original direction and without
the spectral order. Timing rules differ per codec (§5.1).

**Limits.** The author: slow CB decode, sequential only; CS-RA unbounded reference recursion.
Ours: decode rates are 3–4 orders of magnitude below a compute codec; the portfolio's per-graph
search (up to 8 h per arm) is an encoder cost; Julia, not Rust.

**Takeaways for Everygraph.**
- Codec 0, hub handling: none.
- Compact tier (m2-20): it fails m2-20's random-access need (ms per list). As a pure archive it
  sets a size frontier only. The one transferable idea is the portfolio: try both directions
  (G and Gᵀ) and keep the smaller. Cheapest test: count codec-0 bits on lj and twitter-sym for
  out-lists vs in-lists in the m1-16 census (sizes only).
- Determinism: exact decode, but adaptive mixing in floating point would need care in a port.

**Safe claims and do-not-claim.** Safe: "a 2026 preprint reports files 1.7–58.7 % smaller than
WebGraph and Zuckerli on 17 graphs, at decode rates far below both (Dubuisson 2026, Tables
7, 9, 10)". Do not claim: these as independent results (development reuse, single author,
preprint), or any random-access suitability.

**Citation leads.** HyperFast (hyperbolic-embedding compression); Backlinks scheme (Chierichetti
et al.); CLOVE; Petri–Mackenzie BP implementation.

**Decision proposed.** reject for Everygraph's tiers; monitor as the size frontier.
