---
id: drescher-2023-boba
title: "BOBA: A Parallel Lightweight Graph Reordering Algorithm with Heavyweight Implications"
authors: Matthew Drescher, Muhammad A. Awad, Serban D. Porumbescu, John D. Owens
year: 2023
venue: arXiv preprint (cs.DC), v2 21 Jun 2023; no journal reference in the arXiv record
arxiv: 2306.10410
record: arxiv:2306.10410v2
fulltext: https://arxiv.org/abs/2306.10410v2
local: /home/tux/graphlab/papers/storage/2023-drescher-boba.pdf sha256:dbc7e5f4b93a7343a23a954ca291ef70bf9ae712ca4a81464127fc1d344a7d89
code: not read (the paper says "Our code is" available; link cut in the text copy)
read: full
read_parts: [§1–7, Algorithms 2–3, Proposition 10, Corollary 9, Table 1, Figs. 1–7 captions and text, "Summary of results"]
retrieved: 2026-11-30
area: r5-storage
cites: [wei-2016-gorder, arai-2016-rabbitorder, balaji-2018-reordering, faldu-2019-dbg, koohiesfahani-2021-localityanalysis, chen-2022-corder]
cited_by: []
---
**Problem and contract.** A reordering cheap enough to pay back inside one COO → CSR
build plus one kernel run ("Problem 3", §1), for edge lists whose labels are random or
not numeric. Results of the kernels do not change.

**How it works.** Sequential form (Algorithm 2): concatenate the source column I and the
destination column J of the edge list; number each vertex by its first appearance in I++J.
That is all. Inspired by preferential attachment: in a PA graph, attachment order is the
best order for their neighbour score (Corollary 9). For a d-regular COO sorted by
destination it is a (d+1)-approximation of NScore (Proposition 10). Parallel GPU form
(Algorithm 3): each edge slot writes its index into r[v] if smaller, without an atomic
min, then a key map; so the chosen index is "no longer guaranteed to be the lowest" (§4).
An AtomicMin restores the sequential result; the authors found no gain from it. Cost: 2m
reads, O(n) writes, no degree computation.

**Results, with their conditions.** V100 GPU (32 GB) for kernels and BOBA; other orders
on CPU (EPYC 7402, Xeon E5-2698 v4); GPU framework of Osama et al. with merge-path load
balance (§5). **All inputs are randomly relabelled first, and all speed-ups are against
random** (§3.2 last para.: "we measured our success ... against ... randomly labeled
inputs"; degree-based grouping and hub clustering are excluded for that reason). SpMV
after reorder: 1.17–6.25× (median 3.5×) on skewed graphs, 2.25–5.5× (median 3.4×) on road
graphs; end-to-end SpMV including reorder and COO → CSR: 1.36–3.22× (median 2.35×); max
end to end 3.45× ("Summary of results"). The CPU COO → CSR build itself gets 1.3–4.8×
faster (§5, Fig. 4). Triangle counting end to end is 0.6× (slower) on the two Kronecker
graphs (contention). Reorder time: under 100 ms for most graphs; arabic-2005 224 ms
against ~3.5 s for degree sorts and 77 s (Gorder), 93.5 s (RCM) (§5, reordering time);
kron_g500-logn20 17 ms against Gorder 42 s (§1.2.4). Gorder has the best NBR (cache lines
per neighbourhood) everywhere; BOBA is second on road graphs (Table 1). No size or
compression results; no comparison with the publisher's order.

Break-even (paper's own example, §1.2.4): reorder 16 ms, SpMV 9 → 5 ms (a net loss of 16 − 4 = 12 ms
on the kernel alone; the paper writes "11 ms"), but COO → CSR 8,000 → 5,000 ms. So the
payback comes from the build, not the kernel, and only against random labels.

**Limits.** Authors: no help for uniform degree with a random edge order (§1.2.3, §5.6);
TC slows down; Kronecker graphs gain little. Ours: (a) baseline is random labels;
against an input order that already has locality BOBA can do nothing better than restore
it, and on real exports (SNAP, LAW) the natural order is often good (m1-09: twitter-sym
input ids are already better than every cheap order). (b) The GPU version is
non-deterministic. (c) The result depends on the edge order of the file, so it is not
coordinate-free in the LLP sense (boldi-2011-llp §2).

**Takeaways for Everygraph.**
- BOBA's sequential form is "number vertices by first appearance in the edge list", which
  is the default id policy of m2-07 (`plan/issues/m2-07-id-mapping.md`, acceptance: "any
  other key kind by first appearance in the input ... never hash order"). This paper is
  outside evidence that first appearance beats random/hash order for kernels and for the
  CSR build (Fig. 4). Note one difference: BOBA scans all sources, then all destinations
  (I++J); m2-07 uses the smallest input position over the interleaved stream. Which one is
  better for gaps is untested. Cheapest test: on lj with string keys, compare bits/entry
  and log-gap cost of the two first-appearance variants and of random ids (three
  permutations of one CSR; a few seconds each, inside m2-07's planned test).
- Deterministic by construction in our setting: m2-07 already requires the smallest input
  position at any thread count. No new risk; no new code.
- Do not use BOBA as a compaction order: it cannot beat an already ordered input.

**Safe claims and do-not-claim.** Safe: ordering vertices by first appearance in the
edge list gave 1.36–3.22× end-to-end SpMV speed-ups on a V100 against random labels,
mostly from a faster COO → CSR build (Summary, Fig. 4). Do not claim: gains against the
publisher's order; any compression gain; determinism of the parallel version; gains for
triangle counting (it slowed down).

**Citation leads.** Balaji and Lucia's reordering tool (Graph-Reordering-IISWC18) used for
hub sort; Osama et al. GPU framework; Karantasis et al. SC 2014 (parallel RCM); Merrill
and Garland merge-path SpMV. Venue of a published version: not found in the arXiv record.

**Decision proposed.** adopt as evidence only: it supports m2-07's first-appearance
default; no new code. Add the I++J vs stream-order variant to m2-07's planned test.
