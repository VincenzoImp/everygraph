---
id: fan-2017-doable
title: "Incremental Graph Computations: Doable and Undoable"
authors: Wenfei Fan, Chunming Hu, Chao Tian
year: 2017
venue: SIGMOD 2017, pp. 155–169 (extended in ACM TODS 47(2), 2022, doi 10.1145/3500930, not read)
doi: 10.1145/3035918.3035944
record: doi printed on the paper's first page; author list from the paper; found.tsv (coordinator, 2026-11-30)
fulltext: https://homepages.inf.ed.ac.uk/wenfei/papers/sigmod17-Inc.pdf (accepted version)
local: /home/tux/graphlab/papers/found/10_1145_3035918_3035944.pdf sha256:ee0b18c5fc30afe08c65553e31b62d9b1f457544a452cfcc7b64b6d936d3f657
code: none (Java prototypes, not released)
read: full
read_parts: [all sections §1–§7 and acknowledgements; Figures 1–8 as text; the appendix with the proofs is not in this version]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
found_via: missing.md (high) → owner download via found.tsv; cited by feng-2021-risgraph and sahu-2021-graphsurge
cites: []
cited_by: [feng-2021-risgraph, sahu-2021-graphsurge, gong-2021-ingress]
---
**Problem and contract.** For a query class Q, given G, Q(G) and an update ΔG, compute
the output change ΔO with Q(G ⊕ ΔG) = Q(G) ⊕ ΔO. The paper asks when this can be cheaper
than recomputation *with a guarantee*, not on average.

**How it works.** (§1, §3–§5.) Three measures. *Bounded*: cost polynomial in |ΔG| + |ΔO|
and |Q| (the classical notion). *Localizable*: cost decided by the d_Q-hop neighbourhood
of the updated nodes. *Relatively bounded*: cost polynomial in |ΔG|, |Q| and |AFF|, the
change in the data that a given batch algorithm T inspects. Proofs use a new
"Δ-reduction" that preserves boundedness (Lemma 2).

**Results, with their conditions.** Negative (Theorem 1): regular path queries, strongly
connected components and keyword search are *unbounded* already under a single edge
insertion or a single deletion. Known results quoted (§1, §3): bounded algorithms exist
only for shortest paths with positive lengths; single-source reachability is bounded
under insertions and unbounded under deletions. Positive (Theorems 3–4): keyword search
and subgraph isomorphism are localizable; RPQ and SCC are bounded relative to their batch
algorithms (NFA traversal, Tarjan), at O(|AFF| log |AFF|) per unit insertion for SCC.
Experiments (§6): Java, EC2 r3.4xlarge, 122 GB; DBpedia (4.3M nodes, 40.3M edges) and
LiveJournal (4.9M, 68.5M); random updates with equal insertions and deletions. The
incremental algorithms beat their batch counterparts up to |ΔG| = 25–35% of |G| and are
2.4–11.6× faster at 5–20%; for SCC on LiveJournal only 1.2–2.3×, because large SCCs (77% of
the graph) must be split.

**Limits.** No floating-point kernels (PageRank and other iterative numeric results are
outside the paper). Updates are random; no append-only feed. The batch-update
optimisations are 1.6× on average over unit-by-unit processing.

**Takeaways for Everygraph.**
- *Give the capability sheet a precise vocabulary.* The field "after an append" proposed
  in synthesis § 5 can name the guarantee class: **bounded** (cost in the size of the
  change), **relatively bounded** (cost in the change of what the batch kernel reads),
  **localizable** (cost in a neighbourhood), or **none**. For Everygraph's catalog: BFS
  levels and reachability are bounded under insertions only (an append-only `.eg` gives
  only insertions); SSSP with non-negative weights is bounded; SCC is unbounded even
  under one insertion, so an SCC result after an append is "relatively bounded at best",
  and recomputation is the safe default. Cost: text in the capability sheet.
- *Insertions and deletions differ in kind*, not only in speed (single-source
  reachability). This supports keeping retractions (R6) out of 0.1 and out of the first
  maintenance issue (m9-04 b): with appends only, the bounded cases apply.
- *Batch the update*: processing a batch together beats unit-by-unit by 1.3–2.6× (§6);
  Everygraph's batches are natural units.

**Safe claims and do-not-claim.** Safe: "SCC, RPQ and keyword search are unbounded
incremental problems even under one edge update (Fan, Hu, Tian, SIGMOD 2017); single-
source reachability is bounded under insertions only." Do not claim that incremental SCC
is always faster: on LiveJournal the gain was 1.2–2.3×.

**Citation leads.** Ramalingam and Reps (bounded incremental computation, 1996), cited as
[38, 39]; Fan et al. 2011 (incremental pattern matching); the TODS 2022 extension;
Fan et al., "Incrementalizing graph algorithms" (SIGMOD 2021, card fan-2021-incrementalizing).

**Decision proposed.** adopt the vocabulary (bounded / relatively bounded / localizable /
none) for the per-algorithm capability field; no format consequence.
