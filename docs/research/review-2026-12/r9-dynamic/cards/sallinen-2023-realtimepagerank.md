---
id: sallinen-2023-realtimepagerank
title: "Real-Time PageRank on Dynamic Graphs"
authors: Scott Sallinen, Juntong Luo, Matei Ripeanu
year: 2023
venue: HPDC 2023, pp. 239–251
doi: 10.1145/3588195.3593004
record: crossref:10.1145/3588195.3593004
fulltext: owner download 2026-11-30 (ACM DL)
local: /home/tux/graphlab/papers/r9-dynamic/2023-sallinen-realtime-pagerank.pdf sha256:1f08ef509fc38199341dae372201a491211bac0fcdc05ff4a1cb4c57cc984ad9
code: https://github.com/ScottSallinen/lollipop (Go; not read; licence not checked)
read: full
read_parts: [§1–§8, Algs. 1–3, Tables 1–5, Figs. 1–6]
retrieved: 2026-11-30
area: r9-dynamic
cites: [mariappan-2019-graphbolt, kumar-2019-graphone, besta-2023-streamingsurvey, hanauer-2022-dynamicsurvey]
cited_by: []
---
Note: missing.md and queue.md had this DOI as "the published version of Sahu's DF
PageRank". It is not: it is a different paper by a different group.

**Problem and contract.** Keep PageRank (global or personalised, directed, with sinks)
up to date while edge insertions and deletions arrive one by one, and answer a query at
any event. The answer equals the power-iteration result to a tolerance ε (default 10⁻³,
not normalised by |V|), after a final pass for sinks and normalisation (§2, §4).

**How it works.** PageRank as flow: each vertex keeps absorbed mass and a residual; it
absorbs (1−α) of incoming flow and pushes α to its out-neighbours when the change exceeds
ε (Alg. 1, after McSherry's delta formulation). An edge insertion at u sends a negative
delta to u's old targets and the new share to the new target; a deletion does the
reverse (Alg. 2). Flow is conserved except when a vertex becomes or stops being a sink;
sinks are resolved in closed form at query time (Alg. 3). §4.3–4.6 argue correctness
from a "deconstructed" path-sum view: with FIFO order per edge, the final state does not
depend on the order of concurrent changes. Messages to the same target are summed;
topology changes are merged; the update rides on the topology event (§5.3).

**Results, with their conditions.** 16-core Ryzen 9 5950X, 128 GB, NVMe; Go prototype
(Lollipop) with hash-assigned vertex owners (§6).
- From scratch on the final graph: 0.64–0.82× Galois' async PageRank time, Galois'
  CSR conversion excluded (Table 3).
- Tracking every event costs 1.00–1.63× building the final graph and computing once
  (Table 4: Twitter 342.9 s against 210.0 s); so it pays from the second query.
- Against GraphBolt and GraphOne on Wikipedia with many queries: up to 78× and 11×
  shorter batch times (Fig. 6). Tracking error stayed at average L1 1e-11–1e-9 against an
  oracle at each of 2,193 daily queries (Fig. 3).
- §2.2 (citing their earlier work): PageRank in GraphLab, GraphChi, Galois, TOTEM,
  HavoqGT, GraphOne and GraphBolt was correct only for undirected graphs; sinks in
  directed graphs were handled wrongly.

**Limits.** Results are to tolerance, and float sums in message order are not
bit-reproducible. ε is absolute, so larger graphs get relatively more precise answers.
Prototype storage is simple slices.

**Takeaways for Everygraph.**
- *An exact-to-tolerance incremental PageRank needs only O(|V|) state* (mass and residual
  per vertex) and covers deletions — the cheapest "update" in the § 5 table. It is still
  tolerance-only and order-dependent in floats, so synthesis § 5 keeps "recompute for a
  deterministic request; an updated PageRank is a history-keyed result". Where: the
  capability sheet row for PageRank names this as the update method if one is ever
  offered (m9-04 b). Cost: none now.
- *Sink handling is a common bug.* Add a directed graph with sinks (and a vertex that
  becomes a sink after an update) to the PageRank oracle tests. Where: r7-trust /
  m3-16 metamorphic oracle. Cost: one test. Test: sum of scores = 1 and agreement with a
  dense power iteration on a 10-node graph with two sinks.

**Safe claims and do-not-claim.** Safe: "tracking PageRank event by event cost at most
1.63× a single recomputation on the final graph (HPDC 2023, Table 4)." Do not claim
bit-identical results, or the 78× without its condition (many small queries).

**Citation leads.** Their sink-handling paper (ref [39]); Ohsaka et al. 2015 (dynamic
PPR, Gauss–Southwell); Guo et al. 2017 (dynamic PPR on GPU); HavoqGT.

**Decision proposed.** monitor; add the sink test now.
