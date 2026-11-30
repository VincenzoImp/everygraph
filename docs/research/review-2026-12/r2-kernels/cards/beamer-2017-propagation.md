---
id: beamer-2017-propagation
title: "Reducing PageRank Communication via Propagation Blocking"
authors: Scott Beamer, Krste Asanović, David Patterson
year: 2017
venue: IPDPS 2017
doi: 10.1109/IPDPS.2017.112
fulltext: http://scottbeamer.net/pubs/beamer-ipdps2017.pdf
local: /home/tux/graphlab/papers/kernels/2017-beamer-propagation-blocking.pdf sha256:01b540bcc89ca0b886415d9b30cfd0dab65357925044db54f52df93937f2e579
code: none public with the paper (GAP has no PB kernel)
read: full
read_parts: [§I–IX, Alg. 1–3, Tables I–III, Figs. 1–11; read in full by the area author on 2026-11-30 (continuation round)]
retrieved: 2026-11-30
record: crossref:10.1109/IPDPS.2017.112 (openalex:W2730999914)
cites: [beamer-2015-gap]
cited_by: [lakhotia-2018-pcpm, lakhotia-2020-gpop]
area: r2-kernels
---
**Problem and contract.** PageRank (pull baseline from GAP) on graphs whose vertex values
exceed the cache. Same arithmetic, different memory traffic.

**How it works.** Two phases per iteration (§IV). Binning: a push over the out-lists
appends (contribution, destination) pairs to bins, each bin a contiguous range of
destinations whose slice of the sums fits in cache. Accumulate: each bin is read and
added into its slice. Deterministic propagation blocking (DPB): the destination ids are
the same every iteration, so they are stored once; only contributions are written per
iteration, which halves the binning writes. Bin width 512 KB is "typically the fastest"
(§IV, Fig. 10).

**Results, with their conditions.** 2 × 8-core Xeon (Ivy Bridge), 16 threads, 2 × 25 MB
LLC. Table I: friend = 124.8 M vertices, 3,612.1 M edges (the SNAP edges with sparse ids:
59 M more vertices than SNAP's compacted 65.6 M). Table III, per iteration:
- friends: pull 3.72 s, 3,285.2 M line reads, 219.7 M line writes; PB 2.16 s;
  DPB 2.12 s, 769.9 M reads, 541.9 M writes. DPB moves 1,312 M lines against 3,505 M
  (2.67× less, arithmetic) and is 1.75× faster.
- twitter (61.6 M, 1,468.4 M): pull 1.02, DPB 0.69 s (1.48×).
- web (good order): pull 0.44, DPB 0.45 s: no gain.
- PB and DPB execute about 4× the instructions of the pull (§V text, Table III columns).
- Pull moves 3,285 M lines for 3,612 M edges: 0.91 lines read per edge.

Also checked in the full read: the baseline is GAP's pull, validated as faster than CSB,
Galois, GraphMat and Ligra on urand (Table II: 2.49 s vs 3.75–5.06 s). Times exclude bin
allocation and blocking (§VI). Implementation (§VII): bin widths are powers of two; each
thread owns its own set of bins over a static, edge-balanced source range; bins are
written with AVX non-temporal stores through cache-line buffers; the accumulate phase
uses software prefetch and dynamic vertex ranges. The paper's own rule (§VI-C): pull for
high-locality graphs, cache blocking for dense graphs with few vertices, DPB for large
sparse graphs (DPB beats CB below directed degree 36 at 128 M vertices, Fig. 8).

**Limits.** Memory: one or two words per edge of bins (§IV). No aggregation per source
and partition, so it writes one value per edge (GPOP/PCPM write one per PNG entry).
Two-socket machine.

**Takeaways for Everygraph.** PB is the simpler cousin of the partition-centric layout.
With fixed bins per source chunk read in chunk order, each destination still receives its
contributions in ascending source order, so it is deterministic (sota-kernels § 4 item 5
says the same). On SNAP Friendster, where only half of the entries aggregate even at
262,144-node parts (`counts/png-count.md`), PB and PCPM write a similar number of values;
PCPM's advantage there is smaller than on twitter (inference from the counts).
- Where: the #22 prototype, as the baseline variant of the same experiment.
- Cheapest falsifiable test: the GPOP prototype with aggregation switched off is PB.
- Determinism note from §VII: per-thread bins over static source ranges give a fixed
  order only for a fixed thread count. Our form must use fixed source chunks that do
  not depend on the thread count (bins per chunk, read in chunk order).
- Cross-paper scale check (not a ratio): on the same twitter graph, GAP's pull here takes
  1.02 s per iteration (E5-2667 v2, 3.3 GHz) and PCPM's own pull 1.83 s (E5-2650 v2,
  2.6 GHz; lakhotia-2018-pcpm Table 5). PCPM's 4.1× is therefore over a pull about 1.8×
  slower than GAP's.

**Safe claims and do-not-claim.**
- Safe: "GAP's pull PageRank on Friendster read 0.91 cache lines per edge, and
  deterministic propagation blocking cut the traffic 2.67× and the time 1.75× on a
  2 × 8-core Ivy Bridge (Table III)."
- Do not claim: the same factor for SNAP Friendster with compacted ids (their friend has
  124.8 M ids) or for our machine.

**Citation leads.** Buono et al. (ICS'16); Cagra (zhang-2018-graphit's segmenting);
radix-partitioned joins (the database analogy of §IV); citers on SpMV binning.

**Decision proposed.** experiment, as one arm of the #22 prototype.
