# r3-communities: synthesis (checkpoint 1)

Status: checkpoint 1 of the area, 2026-11-30. It answers the area's central question (an
I/O-aware deterministic Leiden), gives a quality protocol, and answers Q2 and Q3 of
AREAS.md. The full survey that PROTOCOL.md now asks for (50+ works read in full) is **not
reached**: 40 cards — 1 full, 20 partial, 2 code reads, 12 secondary (read in full or in
part by the earlier reviews, not again here), 5 abstract. The open frontier is in `queue.md`. Coverage is in § 8.

Labels. **[C]** read in code (file and line). **[M]** a load-independent count we made
(bytes, entries, hashes, modularity). **[R]** a result in a repository result file or lab
README. **[P]** a paper's number on the paper's machine. **[I]** our inference or
arithmetic, not measured. Every time in this file is exploratory unless a result file is
named as official.

## 1. Where the deterministic Leiden loses its I/O

**1.1 The sub-round rule scatters each storage frame over many sub-rounds.**
- At level 0, local moving draws a sub-round per group of 16 consecutive ranked nodes;
  refinement draws one per node; the count is clamp(next_pow2(m/65,536), 4, 1,024), so
  1,024 on Friendster [C: `crates/everygraph-community/src/level.rs` l. 573–600,
  `ROUND_SHIFT = 4` l. 89; refinement `Schedule::Rounds` l. 1051–1091].
- A 4 KiB frame holds the lists of about 26 Friendster nodes (ADR 0029). With groups of
  16 a frame falls into about 26/16 + 1 = 2.6 sub-rounds; with single nodes into about
  26 [I].
- A frame read in one sub-round survives to the next sub-round that needs it only if
  the cache still holds it. With a cache of c = 2.5 GiB over a 10.3 GB store, c ≈ 0.26.

A simple model, reads per frame per pass ≈ 1 + (g − 1)(1 − c) with g the number of
sub-rounds that touch the frame [I], predicts the measured bytes of ADR 0029:

| phase | g (model) | predicted reads of the store per pass | measured [R] |
|---|---|---|---|
| local moving, groups of 16 | 2.6 | 2.2 | 2.08 (85.7 GB / 4 sweeps / 10.3 GB) |
| refinement, single nodes | 26 | 19.5 | 21.0 ((302 − 85.7) GB / 10.3 GB) |
| either, blocks of about 300 nodes (2^14 entries) | 1.09 | 1.07 | not measured |

Measured rows: `bench/results/block-cache/exploratory/20261126-friendster.jsonl` (before
the review, 8G, 2.5 GiB of frames, K = 64), as quoted in ADR 0029 "The cache as built".
**So 70% of the deterministic level-0 bytes are refinement, and the cause is the
per-node draw, not the cache policy.** A bigger cache helps little (ADR 0029: 0.75 and
3 GiB caches missed alike [R]); grouping the draw does.

**1.2 Extrapolation, labelled.** With block-granular draws for both phases, level-0 local
moving (4 sweeps) plus refinement would read about 5 × 1.07 × 10.3 ≈ 55 GB on Friendster
at 8 GiB, against 305–331 GB today [I]. At the 4.96 GB/s that m2-35 measured for merged
64 KiB reads (`lab/m2-35-random-read-probe/README.md`, exploratory), 55 GB is about 11 s
of reading. The in-RAM compute it must hide behind is 42.0 s for the lab's async level-0
local moving (ADR 0029, `leiden_inram.jsonl`) and 115.2 s for production deterministic
level 0 with refinement at load 16 (ADR 0029, "The cache as built"); both exploratory and
not like for like [I]. If reads overlap compute, the 1.5× target of m2-23 is within reach;
this is an extrapolation until E1 runs.

**1.3 The other phases are not I/O-aware either** [C]:
- Production aggregation reads every member's list by random access in member order,
  twice (count pass and write pass) [`aggregate.rs` l. 205–237, 276–312]. Out of core this
  is the access that read 1.80–2.74 TB in the tracer (m4-04). The m2-23 measurement
  avoided it with `max_levels = 1`. The lab's sequential bucket aggregation
  (`lab/m1-02-ooc-leiden/src/seqagg.rs`) is the fix already planned (m4-04).
- The hierarchy writer rebuilds every quotient from level 0 (one more level-0
  aggregation; m4-12 measured it at 0.48–0.53× of Leiden's time on lj and orkut [R]).
- The map's super level runs up to 16 whole-graph coarse Leiden runs (`map/upper.rs`
  l. 82–133, per the audit `community.txt` § 4), and each re-reads the source.
- The deterministic O(n) state is 4.22 GiB at Friendster level 0, above a 4 GiB budget
  before any cache [R: ADR 0029]. About 1 GB of it can go without changing results
  (second review, G5: replace `size` by an exact singleton test; share `target` and
  `proposal`) [I].

**1.4 The sub-round grouping already costs quality on locality-rich graphs, untested.**
Share of adjacency entries whose two endpoints fall in the same group of G consecutive
ids, on the lab CSRs (input order) [M: `data/locality.jsonl`, script `data/locality.py`,
each run under `MemoryMax=4G/6G`]:

| graph | G = 16 (today) | G = 64 | G = 256 | G = 1,024 | random-id expectation at 1,024 |
|---|---|---|---|---|---|
| Friendster | 0.001% | 0.004% | 0.016% | 0.05% | 0.002% |
| web-google | 0.004% | 0.008% | 0.03% | 0.12% | 0.12% |
| orkut | 0.72% | 1.9% | 3.9% | 5.9% | 0.03% |
| twitter-sym | 2.4% | 3.8% | 5.4% | 7.9% | 0.002% |
| lj | 4.3% | 7.6% | 10.5% | 12.7% | 0.03% |
| roadNet-CA | **47.7%** | 61.5% | 71.8% | 79.8% | 0.05% |

These pairs decide in the same sub-round, against frozen state. On Friendster grouping
is free: its ids carry almost no locality. On lj, groups of 1 to 64 changed nothing
measurable: modularity across `--bucket-shift` 0–6 stays inside the seed spread
(`lab/m1-04-det-leiden-scaling/results/seeds-lj-orkut.jsonl` [M]). On roadNet-CA today's
rule already makes almost half of all edges synchronous. Deterministic Leiden was never
measured on a road or web graph in input order (m1-10 is open). This is a D14 quality
risk independent of out of core.

## 2. Design options for an I/O-aware deterministic Leiden

D14 allows any schedule that is a fixed function of the graph, the seed and the level.
It forbids a function of the budget, the threads or the encoding. A block must therefore
be defined by the graph: **a run of consecutive nodes holding about E adjacency entries**
(from the prefix sums of degrees), with a hub larger than E alone in its block. Every
source and codec then gives the same blocks [I].

| option | what changes | reads of the store per sweep | quality risk | D14 | evidence | cost |
|---|---|---|---|---|---|---|
| **A. Block-granular draws** | one draw per block, for local moving and refinement | ≈ 1.07 (model) | neighbours inside a block decide together: on lj 10–13%, roadNet 72–80% of edges (§ 1.4) | holds | Akhremtsev's parallel semi-external LP processes a disk block as a synchronous batch (akhremtsev-2014-semiexternal § 4.1); Mt-KaHyPar draws per element from 256 fixed chunks (gottesburen-2022-detmtkahypar § 2) | a constant and the block table; hashes change once |
| **B. Block-sequential, cross-block synchronous** | as A, but inside a block one worker visits the nodes in order and applies its moves at once to a block-local overlay; other blocks of the sub-round see the frozen state; overlays commit with integer adds at the sub-round end | ≈ 1.07 | intra-block conflicts vanish (they become sequential, like the fast mode); cross-block conflicts ≈ 1/R of the rest | holds: a block's result depends only on the frozen state and its own order | the fast mode is the same visit with blocks of 64 and no freeze, and it gives the best quality we have (ADR 0015: lj 0.7497, orkut 0.6689 at one iteration); no community-detection paper found for the deterministic hybrid; adjacent fields have it: block-asynchronous relaxation in numerical linear algebra (anzt-2012-blockasync; asynchronous across blocks, so only an analogy) and semi-synchronous label propagation, whose convergence proof needs that adjacent vertices never update together (cordasco-2011-semisync, Theorem 1) — which B keeps inside a block and not across blocks [I] | moderate: a per-worker overlay (node → community, community → volume delta), tier-2 review |
| C. Bulk-synchronous + afterburner, storage order | no sub-rounds; decide all, filter, commit | 2 scans | high: m1-04 measured 4 sub-rounds at 1.4–2.3× the work with capped levels [R] | holds | gilbert-2026-pleiden (GPU) | moderate; quality unknown on CPU |
| D. pLeidenR refinement | refinement without sub-rounds: one edge per vertex, forest, pointer jumping, prefix sums | 2 scans | keeps Leiden's guarantees (Theorem 1); its modularity against our greedy refinement is unknown | holds with seeded hashes [I] | gilbert-2026-pleiden § V | 300–500 lines (earlier estimate) |
| E. Leiden-only relabelled working copy | write a seeded-random relabelled copy, visit in storage order | ≈ 1 | none from grouping (random ids); +5% (Friendster) to +26% (lj) store size | holds | lab L1: 1.28× and 1.43× of in RAM at 8 and 4 GiB, async (FINDINGS § M1-02) [R] | one extra write of the store per run |
| F. Colouring (Grappolo, Vite) | sub-round = colour class | as today (colour classes scatter in storage) | low | holds | lu-2015-grappolo | rejected for I/O |

**Recommendation [I], to be decided by experiment:** B for local moving and refinement
at every level that is read through a cache, with E-entry blocks (E about 2^14, a
constant), and swap prevention (krause-2025-detjet § 6) on the cross-block pairs. D is the
alternative for refinement if B's refinement loses quality. A is the fallback if B's
overlay costs too much time in RAM. E stays as the escape hatch for graphs whose ids
defeat B (none known). C and F are not pursued.

Why B and not A: A makes neighbours inside a block synchronous, which § 1.4 shows is up to
80% of the edges on road graphs; B makes them sequential, which is what the fast mode
already does with good quality. B's in-RAM time should sit between the fast mode and
today's deterministic mode: fewer sub-rounds' worth of conflicts, the same barriers [I].
It may also close part of the 1-point orkut gap between deterministic and fast (m1-04
finding 7) [I, hypothesis].

**What does not change.** The O(n) state stays in RAM (semi-external). A fully external
Leiden would look like DSLM: few sub-rounds, each a sort-based pass over the graph
(hamann-2018-dslm § 3.1); that is r8-scale's question.

**Using the budget smoothly (owner's emphasis).** With B, each sweep reads every block
once in a seeded order. A CLOCK cache on such a cyclic visit keeps almost nothing useful
when it is smaller than the store [I], which fits "cache size matters little" in ADR
0029. A smooth rule is **static partial residency**: give the frames left after the O(n)
state to a fixed set of blocks (for example the first k blocks of the store), held across
sweeps; then bytes per sweep ≈ store × (1 − resident share). With 12 GiB and Friendster
(4.2 GiB of state, 10.3 GB store) about 7 GB stay resident and each sweep reads about
3 GB [I]. The choice changes no result (cache only), so it can follow the budget. The
same rule fits level-1 graphs (in RAM if they fit, spilled otherwise) and aggregation
buckets (already in RAM while the accountant allows, m4-04).

**Architecture.** Today the sub-round scheduler (`Schedule`, `take`, `drive_ahead`) is
hard-wired to Leiden's two phases [C: `level.rs` l. 560–713]. Options A and B make it a
general primitive: "a schedule of blocks, a frozen state, a per-block overlay and a
commutative commit". The same primitive serves deterministic LPA/CDLP (m4-09) and
batched k-core peeling. Mt-KaHyPar keeps deterministic splitting as a shared utility
(`parallel::chunking`, used in `local_moving_modularity.cpp` l. 137–150 [C, second review's
copy]). Read-ahead then announces the next sub-round's blocks while the current one runs,
which today stops at sub-round ends (`drive_ahead` works inside one frontier [C]).

## 3. What quality, stability and seed variance cost

- **Quality cost of determinism:** orkut about 1 point below fast at one iteration (7
  seeds against 11 runs), lj slightly above [R: m1-04 finding 7]. Not stated in D14.
- **Seed variance:** deterministic Q varies 2–3× more from seed to seed than fast varies
  from run to run (sd 0.007–0.009 on orkut) [R: m1-04]. A single deterministic run is
  repeatable, not stable. Modularity has many dissimilar near-optima
  (good-2010-degeneracy; aref-2023-heuristics).
- **Stability costs runs.** A seed ensemble of R runs costs R× one Leiden. Edge-support
  weights (tabatabaee-2025-fastensemble) and seed-ARI need R ≈ 10 [P]. Consensus methods
  that build node-pair matrices (lancichinetti-2012-consensus, jeub-2018-consensus) do not
  scale to 10^9 edges; the edge-restricted form does, at O(R·m).
- **Significance costs little if closed-form:** Eq. 19 of guimera-2004-fluctuations and
  Traag's significance (traag-2013-significant-scales) need only sizes and internal
  weights; belief propagation (zhang-2014-significant) took 2,331 s on a 4.3 M-edge graph
  [P] and is out of reach at Friendster scale.

## 4. Quality protocol and non-informative hierarchy detection

**Per release, deterministic mode, on lj, orkut, Friendster, roadNet-CA, web-google and
three planted graphs (LFR and nested SBM, small):**

| item | measure | cost |
|---|---|---|
| modularity against references | Q against NetworKit PLM/ParallelLeiden and GVE-Leiden on this machine, same CSR, 16 threads | 1 run each |
| seed spread | 7 seeds: mean, min, max of Q; mean pairwise ARI | 7 runs |
| fast vs deterministic | Q gap, stated beside D14 | 7 + 7 runs |
| well-connectedness | share of communities with min cut ≤ log10 n (park-2024-wellconnected), on all communities of lj/orkut, a sample of 1,000 on Friendster | min cuts, in RAM per community |
| ground truth | precision and recall against SNAP top-5,000 groups (lj, orkut, Friendster), reported as agreement with one kind of metadata, not accuracy (peel-2017-metadata, Theorems 1 and 3) | from existing runs |
| conductance | median conductance of communities (yang-2012-groundtruth) | one scan |
| significance per level | Traag significance and the ER bound (Eq. 19) at each map level, against the same numbers on a degree-preserving rewired copy | 1 extra run per graph |
| planted recovery | NMI/ARI on the planted graphs, and that a pure configuration-model graph gives a flagged, non-informative top level | small graphs |
| exact optimum | Bayan on graphs ≤ 3,000 edges, as an oracle calibration | small |

**A test that flags a non-informative level or region split (Q3).**
0. Closed-form scores from the quotient graph (clustlibreville-2026, `src/assess.rs`):
   each stored hierarchy level already holds its block edge-count matrix, so its
   microcanonical DC-SBM description length (peixoto-2017-microcanonical, Eq. 13) costs O(quotient entries). A
   level whose description length is not shorter than its parent's adds no supported
   structure. Per block, the label surprise (the Poisson tail of its internal edges under
   the configuration model) names the weakest regions. Both are degree-corrected, unlike
   the ER flag below. Cost: none beyond the quotients the hierarchy writer builds.
1. Free flag: for each region split, compare its within-region modularity with M_ER at
   the region's internal mean degree (guimera-2004-fluctuations Eq. 19). Below about
   1.5× the bound: flag "weak". Deep regions with internal mean degree below about 6 are
   the ones at risk (M_ER ≈ 0.48 at mean degree 6 [I]).
2. Calibrated flag: run the same Leiden on a degree-preserving rewired copy of the region
   (one double-edge-swap pass, seeded) and compare: a split whose modularity or Traag
   significance is within the rewired copy's value is non-informative. Cost: one extra
   region solve, so about 2× the map split cost if run on every region; on a sample of
   regions per level it is cheap.
3. Stability flag: a region whose split has seed-ARI below the level's median (R = 5
   seeds) is unstable. Cost: 5× the split of that region.
4. Display: flagged splits are drawn as "subdivision" (dashed, as the design already does
   for forced splits, ADR 0016), never as communities.

Known failure modes: ER bounds ignore degree skew and clustering, so they under-flag on
social graphs; rewiring destroys triangles, so it may over-flag regions whose structure
is only local clustering; significance (ER null) is inflated by hubs; small regions have
too few edges for any test to say much.

**Does a map need different criteria from science (Q2)? Yes, by goal.** A map is a
descriptive coarse-graining for navigation (schaub-2017-facets § VI;
peixoto-2021-descriptive). It needs bounded fan-out, stable ids across rebuilds, balanced
and connected regions, and labels that say when a split is forced or weak. It may keep a
split that a significance test rejects, because the user still needs to zoom; it may not
present that split as a finding. Scientific clustering needs significance against a
null, stability over seeds, and an objective chosen for the question (CPM or an
inferential model when the claim is "these groups exist"). Modularity and LinLog-type
layouts optimize consistent objectives (noack-2009-layout), so the layout will draw
weak modularity splits as visual clusters too: honesty must come from labels, not from
the layout.

## 5. Experiments proposed, with their cost

| id | question | method | cost | success / abandon |
|---|---|---|---|---|
| **E1** | Do E-entry blocks keep deterministic quality in RAM? | lab b2 or the product branch: `ROUND_SHIFT` replaced by E-entry blocks, E ∈ {2^10, 2^12, 2^14}, options A and B, ± swap prevention; lj, orkut, roadNet-CA, web-google, twitter-sym; 7 seeds, 1 and 3 iterations, 16 threads; Q, sweeps, capped levels, refined community count, hash at 1/4/16 threads | A: a few lines; B: ~200 lines (estimate); runs ≈ 1 h of 16 threads, coordinate | B within the seed spread of today on every graph (and better on roadNet); abandon B if it is below the spread on two graphs |
| **E2** | Bytes and time on Friendster at 8 GiB | the winner of E1 with the block cache (K = 64) and per-phase `MADV_RANDOM`, `max_levels = 1`, cold, interleaved with in RAM | ≈ 1 h of the machine; coordinate | bytes ≤ 70 GB for local moving + refinement; hash = in RAM |
| E3 | Partial residency | E2 with a pinned share of blocks at 8, 12, 16 GiB | small code in the cache; 1 h | bytes per sweep ≈ store × (1 − resident share) |
| E4 | pLeidenR as deterministic refinement | lab prototype; lj, orkut; Q, refined count, hash | 300–500 lines; minutes of runs | Q within the seed spread of greedy refinement |
| E5 | Non-informative levels | description length and label surprise per level (from the stored quotients), Eq. 19 and Traag significance, on lj, orkut and on rewired copies; a configuration-model graph | analysis only on existing hierarchies + rewiring; < 1 h | rewired copies flagged at every level; real graphs not flagged at the top levels |
| E6 | Well-connectedness of our communities | min cut per community (lj, orkut; Friendster sample) | analysis on existing partitions | a number for the protocol |

E1 is the cheapest decisive test. E2 needs the coordinator's window.

## 6. Answers to QUESTIONS.md, where they apply

- **Competitive with the best specialized implementation?** Not known for the product on
  Friendster: no same-machine GVE or PLM run (second review G8). Out of core, no published
  Leiden reaches in-RAM quality; our lab async does (FINDINGS § M1-02). Deterministic out
  of core is behind its own target by bytes (305–331 GB at 8 GiB).
- **Avoid useless work?** No, out of core: refinement re-reads each frame about 20 times per
  pass (§ 1.1); aggregation reads by random access twice; the hierarchy writer repeats
  the aggregation; the super level repeats whole runs.
- **Use the resources given?** The cache size barely changes bytes today; with option B,
  static partial residency makes bytes fall smoothly with the budget (§ 2) [I].
- **Guarantees?** D14 holds by construction under A and B. Thread and platform identity
  alone is no longer unique to us (T11). The grouping already makes
  half of roadNet-CA's edges synchronous (§ 1.4), an untested quality risk.
- **Determinism at least cost?** Block-granular schedules make the out-of-core cost of
  determinism close to the fast mode's bytes (model), not 3–5× (ADR 0029).
- **Honest maps, weak communities, null models?** § 4.
- **Several physical strategies under one contract?** Yes for Leiden: block size,
  residency and read-ahead change no result; the schedule itself is part of the contract
  and must not depend on the budget.

## 7. Takeaways

| # | takeaway | evidence | where it goes | decision proposed |
|---|---|---|---|---|
| T1 | Per-node refinement draws cause about 70% of the deterministic level-0 bytes out of core | ADR 0029 rows; model § 1.1 [R, I] | m4-04, m2-23 leftovers, m4-12 S8 | experiment (E1, E2) |
| T2 | Block-sequential, cross-block-synchronous sub-rounds (option B) are deterministic and read about one store per sweep | construction [I]; fast mode quality (ADR 0015) | m4-04, ADR 0014 amendment | experiment (E1) |
| T3 | Today's groups of 16 make 48% of roadNet-CA's edges synchronous | [M] `data/locality.jsonl` | m1-10, m4-05 | experiment (E1 includes roadNet) |
| T4 | Production aggregation is member-order random access; out of core it must be the lab's bucket aggregation | [C] aggregate.rs | m4-04 (already planned) | adopt |
| T5 | pLeidenR gives a sub-round-free refinement with Leiden's guarantees and two scans of I/O | gilbert-2026-pleiden Theorem 1 [P] | m4-12 S8, m4-04 | experiment (E4) |
| T6 | Static partial residency makes bytes fall with the budget | [I] | m2-23 / m3-22 cache policy, r1-ooc | experiment (E3) |
| T7 | A closed-form ER bound and Traag significance flag weak splits for free; rewired copies calibrate them | guimera-2004 Eq. 19; traag-2013 Eq. 8 [P] | m4-07, m4-05, m4-16 | experiment (E5) |
| T8 | Maps are descriptive: keep forced or weak splits but label them; science needs significance and stability | schaub-2017-facets; peixoto-2021 | ADR 0016, m4-05 | adopt |
| T9 | Well-connectedness (min cut > log10 n) is a missing quality metric | park-2024-wellconnected Fig. 1 [P] | m4-05 | adopt |
| T11 | "No deterministic parallel Leiden exists" is no longer true: clust-libreville-rs (MIT, Rust, Nov 2026) claims labels identical at any thread count and on x86_64/aarch64. Our remaining distinction is identity across sources and budgets, out of core, at 10^9 edges | clustlibreville-2026 (code, design.md) | sota-communities § 5, README and DESIGN claims, r6-systems | adopt (narrow the claim); monitor the crate |
| T12 | Per-level description length and per-block label surprise come free from the quotients the hierarchy already writes | clustlibreville-2026 `assess.rs`; peixoto-2017-microcanonical Eq. 13 | m4-07, m4-16, m4-05 | experiment (E5) |
| T13 | m4-19 (peak grows with threads) has a known fix: fixed-capacity per-worker tables, rows above the cap bumped to a second pass with one shared table; deterministic decisions unchanged | salwasser-2024-terapart § III-B [P] | m4-19 | experiment (m4-19 test) |
| T10 | Infomap's rejection: the 2018 OOM evidence is dated; licence (GPL-3.0) and determinism reasons stand. Nested SBM: scale reason holds on one machine; the Bayesian PP model is worth an offline check | hamann-2018-dslm Table 2; peixoto-2021 l. 2170–2182 | sota-communities § 6 | monitor |

## 8. Coverage and open doubts

Covered: the I/O question in depth (code, ADR 0029 rows, a model and a new
load-independent count); the deterministic schedule literature (DSLM, Mt-KaHyPar 2022 and
2025, pLeiden, Grappolo, Akhremtsev); the main quality and significance works.

Not covered, in `queue.md` as pending: forward citations of the seeds (both citation-graph passes are pending:
OpenAlex's shared budget was spent); Ghasemian et al. 2020; Gates et
al. 2019 (CluSim); Calatayud et al. 2019; Rosvall–Bergstrom 2010; Markov stability and
PyGenStability; Kojaku–Masuda 2018; OSLOM; ModBP follow-ups; Rabbit Order; KaMinPar and
TeraPart label propagation in full; HeiStream and BuffCut; NetworKit ParallelLeiden; the
Nguyen thesis; ν-Leiden; LD-Leiden v2 (secondary only); Blelloch 2012 (secondary only);
CPM resolution choice for maps; hierarchy comparison metrics; map-specific evaluation of
community hierarchies in visualization venues.

Open doubts:
- Option B's in-RAM cost: the overlay adds a lookup per neighbour of a moved node; not
  measured.
- The model of § 1.1 fits two points; the block row is an extrapolation.
- The locality counts use the lab CSRs; the product stores in first-appearance order
  (m2-07), which may differ.
- E-entry blocks make the schedule depend on degrees; a view changes degrees and so the
  blocks. Views already break D14 today (second review G1); the fix must cover blocks too.
