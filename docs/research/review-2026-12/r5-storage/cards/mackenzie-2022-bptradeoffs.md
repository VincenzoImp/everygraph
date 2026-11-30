---
id: mackenzie-2022-bptradeoffs
title: Tradeoff Options for Bipartite Graph Partitioning
authors: Joel Mackenzie, Matthias Petri, Alistair Moffat
year: 2022
venue: IEEE Transactions on Knowledge and Data Engineering (early access 2022, pp. 1–15 in the Crossref record)
doi: 10.1109/TKDE.2022.3208902
record: crossref:10.1109/tkde.2022.3208902
fulltext: author copy (local PDF; origin as recorded in /home/tux/graphlab/papers/storage/)
local: /home/tux/graphlab/papers/storage/2022-mackenzie-bptradeoffs.pdf sha256:7d1b3b4940cff5f7fcfa27546db0aa972d1ec9fd74012a52b0a0e7b538cdc7fa (txt: .../storage/txt/2022-mackenzie-bptradeoffs.txt)
code: https://github.com/jmmackenzie/enhanced-graph-bisection @ a1fa7b928ed2b5ffb1075f76187426b4369f6d22 (MIT, LICENSE and Cargo.toml `rgbisect`, read on raw.githubusercontent; not cloned; read earlier for lab/m1-09 `src/bp.rs`)
read: full
read_parts: [§1–6, Figs. 1–12, Tables 1–7]
retrieved: 2026-11-30
area: r5-storage
cites: [dhulipala-2016-bp, mackenzie-2019-bpreproducibility, mackenzie-2021-fasterbp, boldi-2004-webgraph, ottaviano-2014-pef, lemire-2015-simdbp128, lemire-2018-streamvbyte, pibiri-2020-invertedsurvey]
cited_by: [benocci-2026-annindex]
---
**Problem and contract.** Faster BP for web/social graphs and inverted indexes, at about
the same LogGap. Same contract as dhulipala-2016-bp: a vertex permutation; results
unchanged.

**How it works.** All of mackenzie-2021-fasterbp (cooling C(iter) = iter, estimators Eq. 4
and Eq. 5, median split by Floyd–Rivest with a bitvector S[] of n bits marking side
changes, §4.6), plus:
- Level-synchronized iterative schedule (§5.2, Fig. 8): queues per depth; all sections of
  depth d run in parallel; a barrier before depth d+1. With d0 = 1 it "will compute exactly
  the same document reordering" as the recursive version (§5.2). It removes the inter-level
  contention of work-stealing recursion (Fig. 7) and saves more than 25% of time.
- Partial parallelism (§5.1): parallel gain computations only above depth d′; d′ ≈ 10 beat
  log2 p ≈ 5 on their machine.
- Skipping the first d0 − 1 levels (§5.5, Fig. 11): start from 2^(d0−1) sections of the
  input order. Pays when the input is already ordered (URL), not for graphs.
- log2 x memoized for x < 4,096 (footnote 5): −20% time for the Eq. 2 baseline.
- Complexity with the median split: O(L·M·log N) expected (§4.6).
- Wasted capacity in the start-up levels, Eq. 6 and Table 6: useful fraction 31.8% at
  p = 32 (lower bound, model with M = 10^8).

**Results, with their conditions.** Rust 1.49, Rayon, 2× Xeon Gold 6144, 512 GiB, 32
threads, in memory. Datasets normalized differently from the KDD paper (§3.2): "numeric
values should not be compared across the two papers".
- LogGap tracks compressed size for four codecs (Fig. 3): Pearson r = 0.951 (BIC), 0.940
  (PEF), 0.937 (SIMD-BP128), 0.910 (Stream VByte), over seven datasets and four orders.
  BV also "highly correlated" (§3.3, no number).
- LiveJournal (SNAP soc-LiveJournal1, N = 4.31 M, M = 69.0 M, Table 1), LogGap and seconds
  (Table 3): Random 15.68, Length (degree) order 13.02; BP Eq. 2 7.51 in 565 s; + cooling 7.65
  in 510 s; Eq. 4 7.82 / 491 s; Eq. 5 + cooling 8.46 / 407 s. Google: Eq. 2 4.01 in 24 s.
- Final configuration (level-synchronized, Eq. 5, cooling, median) against the Eq. 2
  baseline (Table 7): LiveJournal 104.0% LogGap in 37.7% of the time (2.7×); Google
  100.9%, 5.9×; Facebook 102.2%, 8.9×; CC-News-En 100.6%, 4.2×.
- Recommended (§4.4): for web graphs Eq. 2 + cooling; for indexes Eq. 5 + cooling.
- Where the time goes (Fig. 12): on LiveJournal and Google most time is in the deep levels;
  on CC-News-En and Facebook the first levels are slowest.
- Thread scaling (Fig. 9): doubling 16 → 32 threads gives 1.0–1.3×.
- The opposite trade (§5.7): no frequency cutoff and min size 8 instead of 16 improve
  compression up to 5% for 8–12× the time (indexes).
- Left out: memory, determinism across thread counts, graph kernels, cold start, any graph
  larger than LiveJournal (no Twitter).

**Limits.** The authors': graph savings are smaller than index savings, and level skipping
does not help graphs (Fig. 11 left). Ours: the input order of the graph runs is "Length"
(degree order), not the natural order, so Table 3 says nothing about gain against an
input order. LiveJournal is the hardest case: the cheapest settings cost 4–13% LogGap
(8.46 against 7.51). No memory number is given; the bitvector S[] and the per-term
frequency arrays scale with n. The level-synchronized claim of an identical order is about
the schedule, not about thread counts; with the median split and equal biases, ties need
a fixed rule (our inference).

**Takeaways for Everygraph.**
- m2-24 quotes "about 3.7× less" for twitter-sym. For graphs the right figure is 2.7× on
  LiveJournal at +4% LogGap, or ~1.1× at +1.9% with Eq. 2 + cooling (565 → 510 s, Table 3).
  Labelled arithmetic: 9,714 s (our lab twitter-sym BP) / 2.7 ≈ 3,600 s ≈ 1 h, only if
  twitter-sym behaves like LiveJournal, which is unknown (our lab saw top levels dominate on
  twitter-sym, 6,700 of 9,714 s, the opposite of their Fig. 12 for LiveJournal). Restate
  m2-24's estimate as "1 h or more, unmeasured".
- Level-synchronized schedule: fits D14 determinism (a fixed function of depth, section and
  seed) and our budget (one level's working set at a time). Barrier per level costs little
  (> 25% faster than recursion, §5.2). Pure Rust (Rayon) like ours; wasm32 single-threaded
  runs the same loop.
- Thread scaling flattens at 16–32 threads (Fig. 9, Table 6): BP is not a "more cores"
  problem; budget it by levels and iterations (m2-24 scope already says depth × iterations
  × m).
- Cheapest falsifiable test: in lab `bp.rs`, add Eq. 4/Eq. 5 and the log2 table; run orkut
  (282 s baseline, −16.4% bits) and report time and bits; accept if ≥ 2× faster at ≤ 1%
  worse bits.
- Licence: MIT; we read, we do not copy (m1-09 did the same).

**Safe claims and do-not-claim.** Safe: on SNAP LiveJournal the authors' fastest BP took
37.7% of the baseline time with 4% worse LogGap, 32 threads (Table 7); LogGap correlates
0.91 with Stream VByte size over their seven datasets (Fig. 3); 16 → 32 threads gave
1.0–1.3× (§5.4). Do not claim: 3.7× on graphs; any memory figure; determinism across
thread counts; gains against natural graph orders (their graph baseline is degree order).

**Citation leads.** Wang and Suel PVLDB 2019; Anh and Moffat DCC 2010 (local modelling for
WebGraph); Pibiri–Venturini clustered Elias–Fano (TOIS 2017); Mackenzie–Petri–Moffat anytime
ranking (TOIS 2022). Benocci et al. 2026 (benocci-2026-annindex) uses this code (EGB) for ANN
graph indexes: a recent graph user.

**Decision proposed.** adopt for m2-24's implementation plan (level-synchronized schedule,
cooling, memoized log2, estimator choice measured on our graphs); experiment for Eq. 4/5.
