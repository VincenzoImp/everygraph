---
id: arai-2016-rabbitorder
title: "Rabbit Order: Just-in-Time Parallel Reordering for Fast Graph Analysis"
authors: Junya Arai, Hiroaki Shiokawa, Takeshi Yamamuro, Makoto Onizuka, Sotetsu Iwamura
year: 2016
venue: IEEE IPDPS 2016, pp. 22–31
doi: 10.1109/IPDPS.2016.110
record: crossref:10.1109/ipdps.2016.110
fulltext: author copy (IEEE personal-use notice on p. 1), local file below
local: /home/tux/graphlab/papers/storage/2016-arai-rabbitorder.pdf sha256:87e20c22e6c816f79a1763428c9f246ac9ac9ae6ff44d49fbb9941f2ecc04313
code: https://github.com/araij/rabbit_order @ f93776e9c1e1d4a8962ee56bc7ff0091e6fe12dd (NTT "Software License Agreement for Evaluation", proprietary: read only, no reuse); clone /home/tux/graphlab/scratch/competitors/rabbit_order
read: full
read_parts: [§I–VI, Algorithms 1–4, Tables I–IV, Figs. 6–12, README.md, license.txt, rabbit_order.hpp (OpenMP and CAS sites)]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2011-llp, lim-2014-slashburn]
cited_by: [balaji-2018-reordering, faldu-2019-dbg, koohiesfahani-2021-localityanalysis, drescher-2023-boba, mehrotra-2024-graphbenchsok, zhang-2025-frontorder, chen-2026-rebo]
---
**Problem and contract.** A vertex permutation that cuts cache misses of SpMV-like kernels
(PageRank first), computed fast enough that reorder time plus analysis time beats analysis
on the unreordered graph ("just in time", §I, Problem 1 in §II-B). Results of the analysis
do not change; the permutation itself is not fixed (see Limits).

**How it works.** Two steps (Algorithm 2). (1) Community detection by incremental
aggregation (Shiokawa et al. AAAI 2013): visit vertices in increasing degree; merge each
into the neighbour community with the highest modularity gain ΔQ (Eq. 1) if ΔQ > 0, else
it becomes a top-level vertex; each merge is a dendrogram edge (§III-B1). Parallel
version (Algorithm 3): lazy aggregation; a 12-byte {degree, child} record per vertex is
updated by 16-byte CAS; a vertex being processed is invalidated by setting its degree to
UINT64_MAX; failed merges are retried later. Edges of a community are gathered only when
the community is itself merged (Algorithm 4). (2) Ordering: DFS of the dendrogram from each
top-level vertex, per tree in parallel, then concatenate (§III-C). So the order is "DFS of a
modularity dendrogram", the same family as m1-09's `hier` order (Leiden, then DFS of the
hierarchy).

**Results, with their conditions.** Dual Xeon E5-2697v2 (2×12 cores, HT, 48 threads),
256 GB; 10 graphs, 0.7 M–118 M vertices, up to 1.95 G edges (Table II). **Baseline is a
random relabelling, not the publisher's order** (§IV, para. 3: publisher orders were
"modified"; LAW graphs are LLP-ordered, README says Rabbit gains little on them). PageRank
to |Δ| < 1e-10, 48 threads. Against random: PageRank analysis 3.37× faster on average, up
to 5.25× on it-2004; LLP 3.34× (5.08×) (§IV-B, Fig. 8). End to end (reorder + PageRank):
2.21× average, 3.48× max; RCM next at 1.08× (Fig. 6). Reorder time: webbase (1.02 G
edges) 13.8 s; LLP about 70 min on the same graph (Fig. 7, §IV-B). Reordering scales
17.4× at 48 threads (Fig. 10). All orders do poorly on twitter (§IV-B). Small graphs
(enwiki, ljournal) gain little because L3 holds most of x (§IV-B). Other kernels,
sequential Boost code, end to end against random: DFS 1.32×, BFS 1.20×, SCC, pseudo
diameter and k-core 2.02–3.39× (Fig. 11). Parallel vs sequential Rabbit: modularity equal
or higher; PageRank time −5.1% to +3.2% (Table IV). Not reported: any size or compression
number; gain against the natural order; memory of the reorder; cold cache.

Break-even (our arithmetic from §IV-B numbers, labelled): end-to-end 2.21× with analysis
3.37× means reorder ≈ T_rand × (1/2.21 − 1/3.37) ≈ 0.16 × T_rand, so Rabbit pays back
within one PageRank run against random ids. Against an input order that already has
locality the analysis gain is smaller (not measured here), and the break-even is not
computable from the paper.

**Limits.** Authors: gains depend on structure; twitter gains little; lightweight kernels
(BFS, DFS) amortise less (§IV-E). Ours: (a) random baseline overstates gains on real
inputs, as the m1-09 brief already says (issue m1-09, literature bullet 3). (b) The parallel
result depends on thread timing (CAS retries, §III-B2: "results may differ from those of the
sequential algorithm"; `rabbit_order.hpp` uses `schedule(dynamic,1)` and CAS), so the
permutation is not deterministic. That breaks D14 if the permutation is stored. (c)
Incremental aggregation is one pass, no refinement: lower modularity than Leiden on some
graphs (Table IV: twitter 0.39). (d) No compression results at all. (e) Licence forbids
reuse.

**Takeaways for Everygraph.**
- m1-09's `hier` order already is the Rabbit idea with Leiden in place of incremental
  aggregation, and it is deterministic. m1-09 measured it against the input order
  (`lab/m1-09-hierarchy-order/results/README.md`, size and kernel tables): −12% to −17%
  bits on lj, orkut, Friendster; PageRank 0.66–0.69 on orkut and Friendster. So no Rabbit
  arm is needed for the decision; cite Rabbit as prior art of "dendrogram DFS" for
  m2-24 / compaction (`docs/research/sota-storage.md` ordering table).
- Rabbit's one transferable idea is speed: a one-pass, degree-ordered agglomeration is
  cheaper than Leiden. Where Leiden has not run, a sequential (deterministic) incremental
  aggregation could give a hierarchy in O(m)-ish time. Cost: a new algorithm; risk low;
  pure Rust; wasm fine sequential. Cheapest test: a sequential incremental-aggregation arm
  in `lab/m1-09-hierarchy-order/src`, compare log-gap cost and time with `hier` on lj and
  twitter-sym.
- Do not reuse the code (evaluation licence).

**Safe claims and do-not-claim.** Safe: Rabbit Order orders vertices by DFS of a
dendrogram built by parallel incremental aggregation (§III); on 10 graphs at 48 threads it
made PageRank 3.37× faster on average than random ids and reordered a 1 G-edge graph in
13.8 s (§IV-B, Figs. 6–8). Do not claim: "Rabbit makes PageRank 3× faster" without "against
random ids"; any compression gain; determinism; any gain on LAW (LLP-ordered) inputs.

**Citation leads.** Shiokawa et al., AAAI 2013 (incremental aggregation). Karantasis et al.
SC 2014 (parallel RCM). Citers 2023–2026 met in the chase: Rebo, FrontOrder, HisOrder,
BOBA, Groot (EuroSys 2025), "Can graph reordering speed up GNN training?" (PVLDB 2024),
Community-based matrix reordering (ISPASS 2023), Esfahani et al. graph transposition (2025).

**Decision proposed.** reject as an implementation (non-deterministic, proprietary,
random-id baseline); monitor as prior art. m1-09's Leiden-DFS order covers the idea.
