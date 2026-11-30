---
id: vandierendonck-2020-graptor
title: "Graptor: Efficient Pull and Push Style Vectorized Graph Processing"
authors: Hans Vandierendonck
year: 2020
venue: ICS 2020, 13 pages
doi: 10.1145/3392717.3392753
record: crossref:10.1145/3392717.3392753
fulltext: owner download (ACM DL), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2020-vandierendonck-graptor.pdf sha256:e164426680b9104bd4a960c9eb2a8631c63473ecee26a0628ce616318c1e1ede
code: https://github.com/hvdieren/graptor (not read)
read: full
read_parts: [§1–7, Figs. 1–12, Tables 1–5]
retrieved: 2026-11-30
area: r2-kernels
cites: [shun-2013-ligra, sun-2017-graphgrind, zhang-2018-graphit, grossman-2018-grazelle, beamer-2012-dobfs]
cited_by: [vandierendonck-2022-sdfp]
---
**Problem and contract.** Vectorize both pull and push edge maps (outer-loop, one vertex
per lane) without atomics and without losing the "skip converged destinations" check.

**How it works.** CleanCut: every vertex has a home partition holding all its in-edges;
one thread runs a partition sequentially (owner computes), so no thread races. Vertices
are degree-sorted, assigned to partitions greedily by in-edge count, relabelled to
contiguous ranges and padded to the vector length. VectorFast: a SELL-like format whose
metadata (remaining degree in K bits, a stop bit) lives in the edge words, so there is
no index array and a converged vertex is skipped in one step. Push: a per-partition
indirection array and edges reordered so no two lanes hit the same destination. A
C++ template DSL (Ligra-style `edgemap`/`vertexmap`) chooses loads or gathers and the
frontier encoding.

**Results, with their conditions.** Xeon Phi 7210 (KNL, 64 cores, HBM as cache), AVX-512,
32-bit ids, 64 threads; orkut, twitter, friendster, RMAT27, USAroad (undirected).
- Skipping converged vertices gives 5–9× for BFS and CC on power-law graphs (Fig. 10).
- Pull beats push 3–10× for BFS, CC, MIS (convergence check per vertex); push beats
  pull for dense-frontier HADI, LVL and APR on skewed graphs (pull/push 0.62–0.98;
  LLC misses per edge for HADI 0.88 pull vs 0.27 push); PR mixed (Table 2).
- 8 → 16 lanes: up to 30.6% (Fig. 11). Formats: pull VectorFast smaller than CSR on
  friendster and USAroad (Table 5).
- Against frameworks (Fig. 12): §5.8 reports average 4.91× over Ligra, 3.22× GraphGrind,
  4.86× GraphIt, 4.06× Grazelle; the abstract reports 2.72×, 2.46×, 2.33× and 4.05×.
  The two sets disagree; neither says how the average was taken.

**Limits.** One KNL machine (slow cores, HBM); BFS, CC, PR only against other
frameworks; sparse iterations not vectorized.

**Takeaways for Everygraph.**
- No change to a takeaway. Owner-computes partitions (all in-edges of a vertex in one
  task) are the race-free push we already get from destination-grouped layouts; with a
  fixed order inside a partition the sums are deterministic (same argument as T1).
- For #52's HyperBall: on skewed graphs Graptor's push was 1.0–1.6× faster than its pull
  for HADI (a HyperANF-like radius estimate). If HyperBall is built, a push arm over
  destination-owned partitions is worth one A/B.
- Vectorization is a small lever on memory-bound kernels (≤ 31% from 8 to 16 lanes);
  skipping converged work is the large one, which our bottom-up BFS and WCC already do.

**Safe claims and do-not-claim.** Safe: "skipping converged destinations gave 5–9× for
pull BFS and CC on power-law graphs (Graptor, Fig. 10, KNL)." Do not quote the 2.33×
over GraphIt without the conflicting 4.86× of §5.8.

**Citation leads.** SlimSell; CVR; VEBO; the follow-up on number formats
(vandierendonck-2022-sdfp).

**Decision proposed.** monitor.
