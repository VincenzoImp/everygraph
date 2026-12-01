# ADR 0015 — Leiden with block-permuted visiting order and a connectivity guarantee

- **Status:** accepted, partly validated
- **Decision:** D15 in [DESIGN.md](../DESIGN.md#4-decisions)
- **Date:** 2026-11-25
- **Amended:** 2026-12-01, by #454 (`f3-02-leiden-schedule`): the schedule of the
  deterministic mode, chosen from r3 E1 ("Amendment" below).

## Context

Community detection is the heart of the map. Fast parallel implementations (GVE, PLM)
visit vertices in id order; Louvain can return disconnected communities; one Leiden
iteration is fast but below the best references.

## Decision

Leiden, visiting vertices in a block-permuted order (blocks of 64 ids), with an explicit
step that splits disconnected communities. One iteration is the fast default; three is
"quality".

## Evidence

All idle, 16 threads, async mode unless noted (FINDINGS § B2 and "Idle-machine re-runs";
`lab/b2-leiden/results/summary.txt`, `lab/b2-leiden/results/quality/`,
`lab/b2-leiden/results/scaling/`, `lab/b2-leiden/results/refs/`,
`lab/a-baselines/results/baselines.jsonl`):
- **Order vs algorithm**: id order costs lj 1.95 and orkut 2.14 modularity points against
  block-permuted order at one iteration (0.7302 vs 0.7497; 0.6475 vs 0.6689), and 3.45 and
  4.47 points against three iterations. Louvain vs Leiden at the same order differ by at
  most 0.37 points (lj 0.7483 vs 0.7497; orkut 0.6726 vs 0.6689). Order matters more, as
  DESIGN says. Like for like on the idle machine it is 2.0–2.1 points at one iteration;
  shared-machine runs on 6 dev cores gave lj 4.2 and orkut 2.6 points.
- **Price of the order**: block-permuted takes 1.38× (lj 0.76 vs 0.55 s) and 1.63×
  (orkut 1.43 vs 0.88 s) the id-order time. FINDINGS' "1.5–2×" is from shared runs; the idle figure was added on 2026-11-25.
- **Iterations**: three iterations reach lj 0.7647 and orkut 0.6922. Best references:
  lj 0.7704 (NetworKit ParallelLeiden at its defaults, 3 iterations with randomized
  order, `refs/lj_nk_leiden_rand.json`) and
  0.7695 (igraph Leiden, 2 iterations, `baselines.jsonl`); orkut 0.6924 (igraph) and 0.6911
  (NetworKit randomized). Three iterations are 0.62–0.74% below on lj and between 0.03%
  below and 0.16% above on orkut. One iteration is 2.7% (lj) and 3.2–3.4% (orkut) below;
  FINDINGS' "0.7–2.7%" is from shared runs; the idle figure was added on 2026-11-25.
- **Connectivity**: Leiden left 0 disconnected communities in every run; Louvain left 85
  (lj) and 18 (orkut). The split-last step fired: +27 communities on lj, +476 on
  Friendster (FINDINGS § B2; shared).
- **Narrowness**: two undirected, unweighted social graphs. No web, road, bipartite,
  weighted or directed graph (DESIGN § 5, item 8).
- *Added 2026-11-25 (#16, FINDINGS § M1-02):* a seeded relabelling of ids at ingest with
  storage-order visits (L1) was measured promising on Friendster (async, 1 iteration, 16
  threads, idle: Q 0.611 against 0.605, and level-0 local moving at its in-RAM cost under
  8 and 4 GiB; `bench/results/ooc-leiden/20261125T160906Z-e501e2cf5727.jsonl`). #146
  (`plan/issues/m1-14-relabel-at-ingest.md`) rejected it: a random relabelling
  costs 5–31% of storage and slows every kernel, and Leiden's quality does not need it.
  The decision is unchanged.

## Consequences

- Production Leiden (#57) is built with these choices. #259 confirms or changes the
  default of one iteration with quality and time at 1, 2, 3 iterations and at
  convergence on six graph families (`design/DECISIONS.md`, 2026-11-25).
- The connectivity step is part of every mode, deterministic and fast.

## What would change our mind

- On the graph families of the validation matrix (#426), block-permuted order does not beat id order in modularity by
  more than the spread from seed to seed, or its time costs more than its quality gains
  against the best references (#61).
- Three iterations fall below the best reference on a family by more than the spread
  from seed to seed (#61 records the comparison). The schedule chosen by r3 E1
  (`f3-02-leiden-schedule`) may amend this ADR: done, "Amendment" below.

## Amendment (2026-12-01, #454): the schedule of the deterministic mode

**Context.** The deterministic mode visits a sweep in sub-rounds; in a sub-round every
node decides against the state at its start. Until this amendment local moving drew a
sub-round for each group of 16 consecutive nodes at level 0 and for each node above it,
and refinement drew one for each node. Out of core a 4 KiB frame holds the lists of about
26 nodes on Friendster, so a pass read each frame in many sub-rounds: 305–331 GB at
8 GiB for level 0 (ADR 0029), about 70% of it in refinement (r3 T1). r3 E1
(`docs/research/review-2026-12/r3-communities/experiments/e1.md`) measured draws per
block of entries (option A) and swap prevention (Krause et al. 2025, § 6).

**The rule of the issue, applied.**

1. *Option B* (block-sequential with a per-block overlay) was not built in E1, so it has
   no measurement and is not adopted.
2. *Option A in both phases* fails: on roadNet-CA refinement cancels almost every join
   when neighbours share a sub-round (Q 0.40 against 0.99), and lj falls below today's
   seed spread (E1 § 3). *Option A in local moving with swap prevention* is in or above
   today's spread on all five E1 graphs, at 0.95–1.08× of today's time (E1 § 4): it is
   adopted for local moving (in the form below, measured again in this issue). For
   refinement, option D was not measured (r3 E4, owned by
   `rs-01-io-aware-leiden`), so refinement keeps its draw per node.
3. *Swap prevention* lowers the sweeps: it removes the 20-sweep cap on four of five E1
   graphs (E1 § 3), and blocks need it (without it, blocks in local moving give Q
   0.69–0.72 on roadNet-CA, E1 § 4). It stays. E1's form cancels every move to the
   larger of two labels that also see moves the other way; in this issue's runs it cost
   modularity on graph500-22 and orkut. The form adopted keeps, per pair of communities,
   the direction whose moves gain more in total: over 5 seeds, graph500-22 0.06961
   against 0.06787 with E1's form, orkut 0.67124 against 0.66473, roadNet-CA, lj and
   web-google within 0.0003 (FINDINGS § F3-02).
4. *E is not a constant.* With E forced to 2^12 at every level, orkut seed 1 collapsed to
   Q 0.003: a coarse level of 38 nodes fell into one block, so every node decided at once.
   On roadNet-CA the level-0 sweeps grow with E (7, 9 and 12 for 2^10, 2^12 and 2^14).
   Elsewhere Q is flat over 2^10–2^14 (FINDINGS § F3-02). So E comes from counts: a
   block holds at most 1/32 of an average sub-round's entries, and at most 2^14 entries, the largest
   size measured. With `R` sub-rounds and `M` entries of positive weight on a level,
   `E = 2^min(14, floor(log2(M / 32R)))`, at least 1. Large levels read runs of 2^14
   entries (64 KiB raw); small levels decide almost node by node.

**Decision.** In the deterministic mode, local moving draws a sub-round for each block:
a run of consecutive nodes cut at the multiples of `E` of the prefix sums of their entries
of positive weight, at every level, the prolongation's included. A sub-round's decisions
are committed with swap prevention. Refinement draws a sub-round for each node. The count
of sub-rounds is unchanged (`clamp(next_pow2(m / 65,536), 4, 1,024)`). The schedule is a
function of the graph, the seed and the level only, never of the budget, the thread
count or the source, so D14 holds unnarrowed (ADR 0014's ladder is not used). Every
deterministic hash changed once with this amendment; for example lj, seed 1, one
iteration: `fce0a7fa87aa9316` before, `14732a6849aafc89` after.

**Evidence** (exploratory; this issue's pull request; result files
`bench/results/leiden-schedule/exploratory/20261201-*.jsonl`). Modularity is
deterministic; times are ratios paired by seed on a loaded machine (load 6–63). 16
threads, raw source, greedy refinement, γ = 1, 7 seeds (twitter-sym 3).

| Graph | Iter. | Before: Q | After: Q | After against before's spread | Time, after ÷ before | Levels at the sweep cap, before → after | Fast mode: Q | After ÷ fast mode, time |
|---|---|---|---|---|---|---|---|---|
| web-google | 1 | 0.97755 [0.97745, 0.97761] | 0.97757 [0.97746, 0.97760] | in | 0.96 [0.88, 1.05] | 5 → 0 | 0.97748 [0.97742, 0.97751] | 1.42 |
| web-google | 3 | 0.97811 [0.97810, 0.97812] | 0.97812 [0.97809, 0.97812] | in | 1.00 [0.96, 1.15] | 5 → 0 | – | – |
| roadnet-ca | 1 | 0.99193 [0.99189, 0.99200] | 0.99213 [0.99209, 0.99215] | above | 1.02 [0.87, 1.12] | 10 → 9 | 0.99231 [0.99229, 0.99232] | 3.01 |
| roadnet-ca | 3 | 0.99315 [0.99311, 0.99318] | 0.99316 [0.99312, 0.99318] | in | 0.95 [0.75, 1.07] | 15 → 10 | – | – |
| lj | 1 | 0.75344 [0.74838, 0.75621] | 0.75250 [0.74644, 0.75630] | in | 0.90 [0.85, 1.01] | 6 → 0 | 0.75305 [0.74743, 0.75841] | 1.39 |
| lj | 3 | 0.76916 [0.76507, 0.77092] | 0.77015 [0.76573, 0.77103] | in | 0.99 [0.89, 1.05] | 8 → 1 | – | – |
| orkut | 1 | 0.67023 [0.66432, 0.68339] | 0.67359 [0.66424, 0.67962] | in | 0.99 [0.93, 1.36] | 3 → 0 | 0.67819 [0.67641, 0.68188] | 1.19 |
| orkut | 3 | 0.69135 [0.68852, 0.69739] | 0.68790 [0.68270, 0.69390] | **below** | 0.96 [0.51, 1.28] | 3 → 0 | – | – |
| twitter-sym | 1 | 0.46645 [0.46520, 0.47653] | 0.47704 [0.47675, 0.47829] | above | 1.04 [1.01, 1.50] | 2 → 0 | 0.47593 [0.47176, 0.48081] | 1.15 |
| europe-osm | 1 | 0.99838 [0.99837, 0.99839] | 0.99838 [0.99837, 0.99839] | in | 1.17 [0.97, 1.58] | 7 → 9 | 0.99887 [0.99887, 0.99887] | 2.96 |
| europe-osm | 3 | 0.99892 [0.99891, 0.99892] | 0.99893 [0.99892, 0.99893] | above | 0.96 [0.88, 2.80] | 17 → 18 | – | – |
| graph500-22 | 1 | 0.07038 [0.06981, 0.07054] | 0.06961 [0.06922, 0.06993] | **below** | 1.01 [0.74, 1.14] | 0 → 0 | 0.06999 [0.06926, 0.07026] | 1.07 |
| graph500-22 | 3 | 0.07515 [0.07473, 0.07531] | 0.07497 [0.07446, 0.07505] | in | 0.89 [0.79, 1.06] | 0 → 0 | – | – |

- The E1 criterion holds on the five E1 graphs at one iteration (in, or above on
  roadNet-CA and twitter-sym), and on europe-osm. Two cells fall below the spread:
  orkut at three iterations, by its median over seeds 1–7 only (over seeds 1–14 it is
  inside, with a mean 0.0022 lower), and graph500-22 at one iteration, about 1% on every
  seed: swap prevention cancels useful moves on a graph with little community structure.
  Its cost and an alternative (the afterburner) go to `m4-12-performance-pass`.
- One hash per graph at 1, 4 and 16 threads (seed 1); on four graphs also over the
  streamed, mapped, compressed and cached sources and under a budget near the peak
  (FINDINGS § F3-02).
- E1's phase profile judges ADR 0014's trigger: not fired (ADR 0014, "What would change
  our mind").

**Consequences.**

- Out of core (Friendster, level 0, 16 threads, block cache of 2.5 GiB, K = 64, under
  `MemoryMax=8G`; the store's data part is 10.3 GB): level 0 read 288.0 and 287.5 GB
  against 330.7 GB before (two runs each). Local moving alone (refinement off) read
  63.2 GB against 106.5 GB: less the 20.3 GB that whole scans read, 1.04 stores per
  sweep against 2.09 (4 sweeps), where the model of r3 § 1.1 gives 1.07. Refinement still reads about
  21.8 stores per pass (224.8 GB). The hash at 8 GiB through the cache equals the hash at
  16 GiB through a memory map, which read the store once (`d6e3ae5f3626bed9`). Times,
  loaded machine (load 35–48): 0.77–0.81× of before, paired by round. Option B or D
  for refinement (r3 E4, `rs-01-io-aware-leiden`), or option E, is what
  `m4-04-ooc-leiden` still needs.
- The deterministic schedule has no other form in the code: the group-of-16 rule and
  the per-node draws of local moving are gone.

## Closed by

#426 (graph families beyond social networks), #259 (default number of iterations, measured on production Leiden).
