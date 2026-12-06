# r7-trust: source cards

One section per source this area read. The heading is the card's id, which the syntheses
cite; the block under it is the card's record (title, authors, venue, identifiers, read
depth); the text after it is the note on the source.

## abedi-2017-rmit

```yaml
title: Conducting repeatable experiments in highly variable cloud computing environments
authors: Ali Abedi, Tim Brecht
year: 2017
venue: ICPE '17 (8th ACM/SPEC International Conference on Performance Engineering), pp. 287-292
doi: 10.1145/3030207.3030229
record: crossref:10.1145/3030207.3030229 (s2:71662b0b173e160f4f994461552b65a3eace2f83)
fulltext: local copy from the earlier review (sota-measurement.md row 4); ACM PDF: https://dl.acm.org/doi/pdf/10.1145/3030207.3030229 (not fetched by script)
local: /home/tux/graphlab/papers/measurement/2017-abedi-rmit.pdf sha256:3c0bae161d5d48d0705cc4ffad04cb41d33d245646324d14bda2d85c10a94182
read: full
read_parts: [§1-5 (short paper), Table 2-3, Fig. 1, 3-7]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [laaber-2019-microbenchmarking, duplyakin-2023-ordering, bulej-2020-duet]
```

**Problem and contract.** Which trial order lets two alternatives be compared on a host
whose speed changes over time? Four designs (Fig. 1): single trial; multiple consecutive
trials (MCT: all of A, then all of B); multiple interleaved trials (MIT: ABAB rounds);
randomized multiple interleaved trials (RMIT: a new random order in each round).

**How it works.** No new runs. They replay 30-day hourly traces of Ubench (CPU, memory),
Bonnie++ (disk) and network benchmarks on EC2 small and large instances (US, EU) from
Schad et al. (2010). A and B are two labels on the same trace, so any significant
difference is false. An experiment = 20 trials per alternative; comparison = non-overlap
of 95% CIs of the means. RFE = share of flawed experiments.

**Results, with their conditions.**
- Survey: of 9 SoCC'16 papers on public clouds, 7 use a single trial and 4 MCT (§ 2).
- Single trial: consecutive hourly trials differ by > 50% in every trace; memory has 17%
  of consecutive pairs > 20% apart (Fig. 3).
- MCT (Table 3): RFE >= 4% for all but two disk traces; CPU small US RFE 10.2% and a
  maximum false difference of 37.8% ("a system is 37.8% better than itself"). Azure
  network trace: RFE 14.3%, max 16.6%.
- MIT fails when the disturbance has a period that matches the trial alternation (Fig.
  6-7: odd trials slower); RMIT gave no non-overlapping CIs on the same traces (Fig. 4c,
  5c, 6c).

**Limits.** Trace replay, not live runs; 2010 EC2; one trial per hour; mean with t-CIs and
the overlap test; RMIT's success is shown on a few traces, with no rate for RMIT in a table.
A short paper.

**Takeaways for Everygraph.**
1. Our `run --interleave` (crates/everygraph-bench/src/harness/run.rs, `schedule`) shuffles
   odd rounds and reverses each even round (A B | B A). That is a counterbalanced variant
   of RMIT: it cancels linear drift inside a pair of rounds, but the order of round 2k is
   fixed by round 2k-1, so a disturbance with a period of two rounds can still align with
   it. Low risk; note it in the README and the bootstrap's i.i.d. assumption (pairs of
   rounds are not independent draws).
2. The default (no `--interleave`) is MCT. Every official comparison and gate should use
   interleaved rounds; m3-26 already requires that for cross-tool ratios.
3. Cheapest test: the m3-26 experiment (kernels-orkut and ingest-text, consecutive vs
   interleaved, n = 10, same window).

**Safe claims and do-not-claim.** Safe: "consecutive trials reported up to 37.8% between
identical alternatives in replayed EC2 traces (Abedi-Brecht 2017, Table 3)". Do not say
37.8% of comparisons were wrong (RFE was 4-14%), or that RMIT was proven on bare metal.

**Citation leads.** Schad, Dittrich, Quiane-Ruiz, "Runtime measurements in the cloud",
PVLDB 2010; Abedi-Brecht's earlier wireless-network RMIT work (cited as their prior paper);
Leitner-Cito 2016 (TOIT, cloud performance variability).

**Decision proposed.** adopt (built); make interleaving the default for official
comparisons.

## ahrens-2020-binned

```yaml
title: Algorithms for Efficient Reproducible Floating Point Summation
authors: Peter Ahrens, James Demmel, Hong Diep Nguyen
year: 2020
venue: ACM Transactions on Mathematical Software 46(3), article 22, 1–49
doi: 10.1145/3389360
record: openalex:W3041643290
fulltext: people.eecs.berkeley.edu/~demmel/ma221_Fall23/J115_… (author copy, per earlier review)
local: /home/tux/graphlab/papers/numerics/2020-ahrens-efficient-reproducible-sum-toms.pdf sha256:e4d3de5d7fa6b26cfb2c750123965162683d9a81825ea2e4963fa03c910ff174
read: full
read_parts: [§1–2, §3 (definitions; proofs skimmed), §4.1–4.3, §5.5–5.8 with the op counts, §6.1.1 (statement; proofs §6.1.2 skimmed), §6.2 Table 2, §7, App. A.1–A.2]
retrieved: 2026-11-30
area: r7-trust
cites: [demmel-2015-reproducible]
cited_by: []
```

**Problem and contract.** The "binned number": a K-fold accumulator of 2K floats that
gives the same bits for any order, partition and reduction tree, needs only to-nearest
rounding (any tie rule) and bit operations, reads the data once and needs one reduction.
It handles Inf, NaN and intermediate overflow reproducibly (NaN bits are not promised,
§1 goal 3). Error (Table 2, double, K = 3, W = 40): 2^-80·n·max|x| + 2^-50·|T|, with a
final conversion adding at most 7 ulps. Not exact, not correctly rounded.

**How it works.** Exponent range cut into fixed bins of W bits (§3). Each collector k
has a primary field Y_kP (stored as an offset from 1.5·ε^-1·2^a, so the add of x|1
deposits exactly the slice of x in that bin) and a carry field Y_kC that counts
renormalizations (§4.1). Only the K highest non-empty bins are kept; the index is
implicit in the exponent of Y_0P (§4.2). Vector add (Alg. 5.7) deposits up to 2^(p−W−2)
= 2^11 values between renormalizations. Merge (Alg. 5.8) aligns two binned numbers and
adds fields. Capacity 2^64 summands for double, 2^33 for single (§6.2).

**Results, with their conditions.** No new timings in this paper.
- Op count (§5.6), K = 3, W = 40, no exceptions: ≈ 9.011n FP ops + 3.011n integer ops +
  0.005n branches; with exception handling ≈ 12n FP + 12n integer. From the formula
  n(2^(W−p+2)(7K+2)+3K), K = 2 costs ≈ 6n FP ops (arithmetic, not stated in the paper).
- Runtime is quoted second-hand: the similar algorithms of the 2015 paper ran "within
  1.2 to 1.6 times" conventional summation (§5.6, §6.2, citing [15] Fig. 4–5).
- Memory: 6 words for K = 3 (48 B in double); K must be ≥ 2 for useful accuracy (§6.2).
- App. A.2: with the IEEE 754-2019 augmented addition as one instruction, the deposit
  would cost K = 3 FLOPs; no common CPU has it.

**Limits.** Accuracy, not exactness: under heavy cancellation the result can have few
correct bits. The renormalization period (2,048 adds) and parameter choices are argued,
not measured ("out of the scope", §6.2). Decimal and half precision are not covered.

**Takeaways for Everygraph.** Mechanism comparison for global scalars (one accumulator
per worker, merged in any order):
| | ExactSum (ours) | binned K=2 | binned K=3 | Neal small | Neal large |
|---|---|---|---|---|---|
| exact? | yes | no | no | yes | yes |
| memory | 544 B | 32 B | 48 B | 536 B | ~40 KiB |
| per add | 3 i64 adds + shift + branch | ~6 FP + ~2 int | ~9 FP + ~3 int | 2 adds + branch | 1 add + count |
| merge | carry 2×68 + 68 adds | K aligned adds | K aligned adds | ~ final scan | flush 4,096 |
Per-add costs are of the same order. ExactSum alone gives "parent total = sum of
children, exactly" and the correctly rounded value. So binned summation is the cheaper
choice only where memory per accumulator matters (one per node or per community), and
there our fixed-point i64 (8 B, one integer add) is cheaper still (hallberg-2014-integer).
Where to note it: docs/research/sota-numerics.md § 3.3 already rejects option C; this
card confirms it with the full op count. Cheapest test: none needed unless a per-entity
float sum with > 2^62 dynamic range appears; then compare K = 2 binned vs two-limb
fixed point on Friendster σ updates.

**Safe claims and do-not-claim.** Safe: "a 6-word binned accumulator gives order-
independent sums at about 9 FP ops per element (Ahrens et al. 2020)". Do not claim a
measured runtime from this paper; do not call it exact or correctly rounded.

**Citation leads.** ReproBLAS (bebop.cs.berkeley.edu/reproblas); IEEE 754-2019 §9.5
augmented operations; Mukunoki et al. on reproducible GPU BLAS; Iakymchuk et al.
(ExBLAS lineage, see collange-2015-exblas).

**Decision proposed.** reject for scalars (ExactSum is stronger at similar cost);
monitor as the fallback for per-entity float sums.

## arteaga-2014-bitrep

```yaml
title: Designing Bit-Reproducible Portable High-Performance Applications
authors: Andrea Arteaga, Torsten Hoefler, Oliver Fuhrer
year: 2014
venue: IEEE 28th International Parallel and Distributed Processing Symposium (IPDPS 2014), 1235–1244
doi: 10.1109/IPDPS.2014.127
record: openalex:W2132161525
fulltext: htor.inf.ethz.ch/sec/bitrep-ipdps.pdf (author copy, per earlier review)
local: /home/tux/graphlab/papers/numerics/2014-arteaga-bit-reproducible-portable.pdf sha256:ec2482faffe9513ae214b046caa9831484238fc4ea7c3f6f05fb00d7558a2410
read: full
read_parts: [§I–VI, Fig. 1–2, Fig. 7–8]
retrieved: 2026-11-30
area: r7-trust
cites: [demmel-2015-reproducible, blelloch-2012-internal, bocchino-2009-default]
cited_by: [muller-2018-aggregation]
```

**Problem and contract.** Same output across runs, hardware, software environment, data
distribution and process count, for weather/climate codes (MeteoSwiss COSMO). Scope:
algorithm and programming level, not compilers in general.

**How it works.**
- Transcendentals (§II-C): the C/C++/Fortran standards leave libm results open, so they
  port the CUDA math library to portable C (removing rsqrt and similar), giving one
  implementation for CPU and GPU.
- FMA (§II-B): a*b+c may or may not be fused by the compiler; brackets usually stop it,
  but standards do not require it.
- Reductions (§III): pre-rounding with extractors, as Demmel–Nguyen, but a "single-sweep"
  variant that updates the extractor set on the fly (Fig. 5), so one pass and one
  MPI_Reduce suffice; k levels set the accuracy.
- Applications (§IV): FEM assembly, sparse matrix build (CRS with duplicate entries),
  stencils: fixed operation order where the mesh fixes it, reproducible reductions where
  the data distribution does.

**Results, with their conditions.**
- Portable transcendentals vs native libraries, 2^22 inputs per function (Fig. 1–2):
  geometric mean time ratio 0.83 over five systems (Opterons, Tesla K20X with CUDA 5.5,
  glibc 2.12): the portable code was faster on average.
- Single-sweep reduction, 128 MPI processes on Xeon E5-2670 (Fig. 8): overall loss 40%
  (k = 2) and 80% (k = 3) in cache; under 10% for large arrays out of cache.
- Accuracy (Fig. 7): Single 3 and Double 2 returned the exact result in every test.

**Limits.** The libm study compares against old platform libraries; correct rounding is
not attempted. No shared-memory threads. The sparse-assembly claim is argued, not timed.

**Takeaways for Everygraph.**
1. Our pinned pure-Rust `libm` (crates/everygraph-core/src/math.rs) is the same choice:
   one implementation compiled for every target, not the most accurate one. Their 0.83×
   says a portable libm need not be slower; ours is called per node at most (layout,
   estimators), so speed is not the question. Keep R2/R14.
2. Their rule split matches ours: fix the order where the data fixes it (per-node pull
   in CSR order), use an order-free sum where distribution decides (globals, buckets).
   It is a published precedent for the per-node vs global split in ADR 0014.
3. Their CRS assembly with duplicates is our ingest of multi-edges. Already handled:
   `pair_sum` sums a pair's event weights with `ExactSum` and rounds once
   (crates/everygraph-ingest/src/build/columns.rs l. 233–243). Nothing to do.

**Safe claims and do-not-claim.** Safe: "a portable libm compiled from one source gives
bit-identical results across CPU and GPU at no average speed loss (Arteaga et al. 2014,
geomean 0.83× on five systems)". Do not generalize the 0.83× to glibc 2.4x or to
correctly rounded libraries.

**Citation leads.** Defour et al. proposal to standardize math functions (their [8]);
Corden and Kreitzer 2009 Intel report on FP consistency; Jooybar et al. (GPU
determinism hardware); Chiang et al. (MPI non-determinism).

**Decision proposed.** adopt as evidence for R2 and the per-node/global split; nothing
to build.

## ba-2024-cert

```yaml
title: "CERT: Finding Performance Issues in Database Systems Through the Lens of Cardinality Estimation"
authors: Jinsheng Ba, Manuel Rigger
year: 2024
venue: ICSE 2024
doi: 10.1145/3597503.3639076
arxiv: 2306.00355
record: arxiv:2306.00355 (v3); s2 match by title
fulltext: https://arxiv.org/pdf/2306.00355
local: /home/tux/graphlab/papers/r7-trust/2024-ba-cert.pdf sha256:74371600f77190fe00077f95b450ce81e729bd6d2f56b8c2eecb085bce204f4d
read: full
read_parts: [abstract, §1–2 (motivational study, Table 1), §3 (rules, Table 2), §4 Q1–Q4 (Tables 3–5), §5–6]
retrieved: 2026-11-30
area: r7-trust
cites: [rigger-2020-tlp]
cited_by: []
```

**Problem and contract.** Performance bugs in a query optimizer have no ground truth: no
one knows the "right" run time. CERT tests the optimizer's cardinality estimates instead
of run times. Property: if a query Q′ is more restrictive than Q (INNER JOIN instead of
LEFT JOIN, an added WHERE, DISTINCT added), then EstCard(Q′) ≤ EstCard(Q)
("cardinality restriction monotonicity"). A violation flags a likely performance issue.

**How it works.** SQLancer generates a database and a query; 12 rewrite rules (Table 2)
derive a more restrictive query; both go through `EXPLAIN`; the estimated row counts are
compared. Queries are never executed, so the check is immune to timing noise and runs at
high throughput. Bug reports are minimized by delta debugging that keeps the violation.

**Results, with their conditions.** MySQL, TiDB, CockroachDB: 13 unique issues, 11
confirmed or fixed (85%), 0 reported as false alarms (Table 4, § 4 Q1). Fixes of two
issues sped up a test query by 20% and 17% (ten runs each; small, own test case).
Throughput: 714.54 test cases/s against AMOEBA's 1.85 on CockroachDB, mean of 10
one-hour runs ("386×"; the authors say the two find different issues, so the ratio is not
a like-for-like comparison). AMOEBA's own CockroachDB reports: 25 issues, 6 confirmed or
fixed (24%) — as cited by CERT (Table 4), not checked in AMOEBA's paper.

**Limits.** Monotonicity is a heuristic: an implementation may legally break it (the
authors excluded rules they found to give false alarms, § 3). Only estimates are tested,
not the plan choice or the run time. Small DBs and short campaigns; no recall measure.

**Takeaways for Everygraph.**
1. **A planner monotonicity oracle (new for us).** Our planner (`everygraph-kernels/src/
   planner/`) produces estimates without running: peak memory, bytes read, passes,
   estimated time. Monotone relations that must hold: (a) more budget never increases
   estimated bytes read or estimated time, and never turns a "fits" plan into a refusal;
   (b) a view (subset of nodes or edges) never needs more memory or I/O than its parent
   for the same kernel and budget; (c) more threads never increase the estimated peak
   beyond the per-thread terms. Run them over a grid of budgets (every 256 MiB from 1 to
   64 GiB) on generated graph shapes. Where it goes: a new test family in
   `crates/everygraph-memtest` or the planner tests; the owner's "no cliff at 63 vs 64 GiB"
   question (QUESTIONS.md) becomes a checked property at the estimate level. Conditions:
   only cliffs that the cost model itself predicts; cliffs from the real machine need run
   time checks (below). Cost: about 150 lines of test code, seconds in CI; no noise.
   Cheapest falsifiable test: sweep the budget for PageRank and WCC on Friendster's
   planned sizes and list every budget where the estimate jumps by more than 1.5×
   between two adjacent budgets; each jump is either explained (a regime switch) or a bug.
2. **Estimated vs actual.** CERT trusts no run time. For ours, keep the run-time check
   (estimate vs measured bytes and peak, P-9) separate and nightly; the estimate-only check
   goes in every pull request.

**Safe claims and do-not-claim.** Safe: "an estimate-only monotonicity check found
optimizer issues without running queries, with no reported false alarms in 13 reports on
three DBMSs." Do not claim it finds all performance bugs, or that a monotone cost model
has no cliffs at run time.

**Citation leads.** AMOEBA (Liu et al. ICSE 2022, DOI 10.1145/3510003.3510093; closed copy);
APOLLO (Jung et al. PVLDB 2019, performance regressions across versions); Leis et al.
"How good are query optimizers, really?" (PVLDB 2015); SQLancer; Ba & Rigger's later work
on query plans ("Testing database engines via query plan guidance", ICSE 2023).

**Decision proposed.** experiment — build the planner monotonicity check; it is cheap,
noise-free, and directly answers the cliff question at the estimate level.

## ba-2024-dqp

```yaml
title: "Keep It Simple: Testing Databases via Differential Query Plans"
authors: Jinsheng Ba, Manuel Rigger
year: 2024
venue: SIGMOD 2024 (PACMMOD 2(3), art. 188, pp. 1-26)
doi: 10.1145/3654991
record: crossref:10.1145/3654991
fulltext: https://bajinsheng.github.io/assets/pdf/dqp_sigmod24.pdf (author's page, linked from manuelrigger.at/publications; CC BY-NC 4.0)
local: /home/tux/graphlab/papers/r7-trust/2024-ba-dqp.pdf sha256:019cc44834c54a603ff9abfdd26722f30f6846d7e9e89e20a2692e1b63864313
read: partial
read_parts: [abstract, §1, §2-3 (study of TQS bug reports, Table 1)]
retrieved: 2026-11-30
area: r7-trust
cites: [rigger-2020-norec, rigger-2020-tlp, rigger-2020-pqs, mckeeman-1998-differential, klees-2018-fuzzing]
cited_by: []
```

**Why here.** Lead (a) from the area lead: differential testing across *plans of the same
system*. Our analogue is the planner's forced regimes and the mask-vs-materialized view rule.

**Problem and contract.** Logic bugs in join optimisations. A sophisticated prior method (TQS)
splits tables and checks joins; the authors found that 14 of TQS's 15 unique bugs were reported
by showing different results for the same query under different plans (abstract, §3).

**How it works.** Run the same query with different plans forced through the system's own
query hints and system variables, and compare results. Less than 100 lines per system
(abstract, §1).

**Results, with their conditions.** MySQL, MariaDB, TiDB. Reproduced 14 of 15 unique TQS bugs
and all 10 join-related ones; found 26 new unique bugs, 21 logic bugs. Complementary: 81% of
DQP's logic bugs are not found by NoREC and TLP, and DQP misses 86% of theirs (abstract, §1).

**Limits.** Only bugs that some *other* plan avoids; a bug present in every plan is
invisible - the same blind spot as our cross-configuration identity. Depends on hints that
the system exposes. I did not read the evaluation sections in detail.

**Takeaways for Everygraph.**
1. *Our cross-configuration identity is DQP.* The determinism grid (threads, chunks, sources,
   regimes, budgets) and m7-04's rule "mask and materialized view give the same bits" are
   differential testing across plans. DQP's result says such a simple oracle finds bugs that
   partitioning and NoREC miss, and vice versa: keep *both* identity and m3-16 relations; neither
   subsumes the other.
2. *Force every plan the planner can choose.* Expose test-only switches for each planner
   decision (mask/materialize, in-memory/out-of-core, edge-map source, spill on/off), and let
   the oracle force each one on small graphs - the planner would never pick out-of-core on a
   100-node graph, so without forcing those paths only run on big graphs. Where: m3-02
   planner, oracle plug-in harness. Cost: one enum per decision. Falsifiable: count planner
   branches reached by the CI corpus with and without forcing (`TEST()` counters,
   zhou-2021-foundationdb).
3. *Claim wording.* Identity across plans is evidence of consistency, not of correctness
   (the oracle README already says this).

**Safe claims and do-not-claim.** Safe: "forcing different plans of the same query found 26
new bugs in three SQL systems with < 100 lines per system (Ba & Rigger 2024)". Do not claim
plan-differential tests show correctness.

**Citation leads.** TQS (Tang et al., SIGMOD 2023, verify); Query Plan Guidance (Ba & Rigger,
ICSE 2023); CERT (ba-2024-cert) by the same authors for performance.

**Decision proposed.** adopt (forced-plan switches for every planner decision, run by the
oracle on small graphs).

## ba-2026-coverage

```yaml
title: Metamorphic Coverage
authors: Jinsheng Ba, Yuancheng Jiang, Manuel Rigger
year: 2026
venue: ISSTA 2026 (PACMSE 3(ISSTA), art. ISSTA013, pp. 293-315)
doi: 10.1145/3832104
record: crossref:10.1145/3832104 (arxiv:2508.16307v2)
fulltext: https://arxiv.org/pdf/2508.16307
local: /home/tux/graphlab/papers/r7-trust/2025-ba-metamorphic-coverage.pdf sha256:75bd5c1399aff5c9a409696d570a22361383d7954c394a36ef2ba5a0e8d675ff
read: partial
read_parts: [abstract, §1, §4 definition (from §1 example), evaluation Q1 (Fig. 2, Table 3), Q2 head, Q4 (guidance, Fig. 3), threats]
retrieved: 2026-11-30
area: r7-trust
cites: [rigger-2020-norec, rigger-2020-tlp, segura-2016-survey]
cited_by: []
```

**Why here.** Lead from the area lead (d). It is a 2025/26 result that line coverage and
mutation score are poor ways to rank metamorphic relations - directly useful for ordering
m3-16's relations.

**Problem and contract.** How to judge a metamorphic testing method *before* a long bug hunt.
Bug counts are a posteriori and hard to de-duplicate; line coverage cannot tell relations
apart; mutation testing is expensive and saturates (§1).

**How it works.** Metamorphic Coverage (MC) of a source/follow-up pair is the symmetric
difference of their coverage sets, Cov(t1) △ Cov(t2), accumulated over a run (§1 example:
for |x - y|, swapping x and y covers both branches differently, MC = {3, 5}; adding a constant
to both gives MC = ∅ and cannot find the bug). Any coverage criterion can be used.

**Results, with their conditions.** Five MT methods for DBMSs, compilers and solvers; 64 bugs
with known fixes; 60-core machine, 10 repetitions (§5).
- The code measured by MC overlaps the fix of 50 of 64 bugs (Q1).
- Pearson correlation of MC with bug numbers above 0.9 for SQLite and DuckDB, 0.13 above line
  coverage on average; TVM and CVC4 excluded for too few bugs (Q1, Table 3). Mutation score was
  "consistently approaching 100%" and was dropped as uninformative.
- MC is 4x more sensitive than line coverage, 6x smaller in value, 359x cheaper than mutation
  score (abstract, Q2-Q3).
- As fuzzing feedback in SQLancer for NoREC and TLP, 24 h × 10 runs: 6.2 bugs on average vs
  4.4 with code-coverage guidance (+41%), query-plan guidance 6.5; better on 10 of 11 targets
  (Q4, Fig. 3).

**Limits.** Same group as the methods evaluated; "bugs" in 24-h runs are counted with
SQLancer's tooling, and the paper itself says unique logic bugs are hard to identify;
correlations rest on few points per system. Overlap "with the fix" is a weak test because MC
still covers a sizeable part of the code.

**Takeaways for Everygraph.**
1. *Rank m3-16's relations cheaply (decision 1).* For each relation, run source and follow-up
   under `cargo llvm-cov` on the CI corpus, compute the symmetric difference of covered
   lines in `everygraph-kernels` and `everygraph-format`, and order relations by it. Expected,
   from the principle: R5 (reverse: in-adjacency path), R3 (subgraph: different sizes and
   chunking), R7 (weights: weighted paths) high; R1 (relabel) and R12 (isolated nodes) low.
   Cost: one script; coverage tooling runs on free runners. Falsifiable: compare the MC ranking
   with each relation's kill count on seeded bugs and cargo-mutants mutants; if they disagree,
   trust kills.
2. *Make follow-ups differ on purpose.* Run the follow-up under another configuration (other
   source, regime, thread count) so the pair's coverage differs; this raises MC by design and
   joins m3-16 with the determinism grid (chen-2018-metamorphic, takeaway 3).
3. Mutation score of a bug-finding suite saturates: another reason not to use it to compare
   oracle families (just-2014-mutants, zhao-2026-replication).

**Safe claims and do-not-claim.** Safe: "relations whose source and follow-up runs cover
different code found more bugs in five MT methods (Ba et al. 2026)". Do not claim MC predicts
bugs in graph kernels; untested there.

**Citation leads.** Query Plan Guidance (Ba & Rigger; used as a baseline in Q4; venue not checked); Cao et al. on dissimilarity
of executions (via segura-2016-survey); Asrafi et al. on coverage and MR effectiveness.

**Decision proposed.** experiment (MC ranking of R1-R12 as part of m3-16's per-relation report).

## bae-2021-rudra

```yaml
title: "RUDRA: Finding Memory Safety Bugs in Rust at the Ecosystem Scale"
authors: Yechan Bae, Youngsuk Kim, Ammar Askar, Jungwon Lim, Taesoo Kim
year: 2021
venue: SOSP 2021
doi: 10.1145/3477132.3483570
record: crossref:10.1145/3477132.3483570
fulltext: https://gts3.org/assets/papers/2021/bae:rudra.pdf
local: /home/tux/graphlab/papers/r7-trust/2021-bae-rudra.pdf sha256:7266dceb00b48870e5ab8585e3d89939e7fa549c52496f17c3cf1435f6319ebe
read: partial
read_parts: [abstract, §1, §3 (three bug patterns: panic safety, higher-order invariant, Send/Sync variance), §6.2 (comparison with fuzzing and Miri)]
retrieved: 2026-11-30
area: r7-trust
cites: [xu-2021-rust-cves]
cited_by: [jung-2026-miri]
```

**Problem and contract.** Find memory-safety bugs in unsafe Rust across the whole registry,
fast, with tunable precision.

**How it works.** Two static analyses on Rust's HIR/MIR: unsafe dataflow (lifetime bypass
that can be observed by a panic or by a caller-supplied trait implementation) and Send/Sync
variance (an `unsafe impl Send/Sync` for a generic type with bounds weaker than its
fields need). Three bug patterns (§ 3): **panic safety** (a panic leaves an invalid state,
e.g. `set_len` before initialization, CVE-2020-36317 in `String::retain`), **higher-order
invariant** (unsafe code trusts a safe trait implementation — `Borrow`, `Read` — to behave),
**Send/Sync variance**.

**Results, with their conditions.** 43k packages scanned in 6.5 hours; 264 new memory-safety
bugs, 76 CVEs, 112 RustSec advisories (51.6% of memory-safety advisories since 2016)
(abstract). Fuzzing harnesses run 24 h with ASan/MSan/TSan found none of eight RUDRA bugs
in the six packages that had harnesses (Table 6); Miri with all tests found none of nine,
used 3.24× RUDRA's memory and 5 min to 20 h CPU per package (§ 6.2). Two lints went into
Clippy: `uninit_vec`, `non_send_fields_in_send_ty`.

**Limits.** Pattern-based: misses bugs outside the three patterns; false positives at low
precision settings.

**Takeaways for Everygraph.**
1. Dynamic tools miss these patterns: our Miri and fuzzing do not cover them. The patterns
   to review in our unsafe code: panic safety in buffer building and in decoders; the
   higher-order invariant of `unsafe trait Source` (edge-map kernels trust a source's
   lists to be in range). Making `Source` an `unsafe trait` is the remedy RUDRA's class
   calls for (the implementer promises) — **level**. Its five implementations
   (`edge_map/source.rs`, `compressed_stream.rs`, `view.rs`) are where the promise must be
   proved; the "hostile but decodable adjacency" fuzz target (sota-testing challenge 6)
   tests it.
2. Turn on `clippy::non_send_fields_in_send_ty` (nursery) in the workspace; `uninit_vec`
   is already deny-by-default (correctness group). Cost: one line; risk: none.
Licence: RUDRA is open source (not checked further; we would not ship it).

**Safe claims and do-not-claim.** Safe: "static patterns found unsafe-Rust bugs that
24-hour sanitizer fuzzing and Miri did not, in the packages compared." Do not generalize the
fuzzing/Miri comparison beyond those six to nine packages.

**Citation leads.** Miri (POPL 2026); Qin et al. PLDI 2020 (UAFDetector); SafeDrop; Rupair;
Lockbud (Qin et al.).

**Decision proposed.** adopt — one lint, and a panic-safety checklist for unsafe reviews.

## barrett-2017-warmup

```yaml
title: Virtual machine warmup blows hot and cold
authors: Edd Barrett, Carl Friedrich Bolz-Tereick, Rebecca Killick, Sarah Mount, Laurence Tratt
year: 2017
venue: Proceedings of the ACM on Programming Languages 1 (OOPSLA), article 52, pp. 1-27
doi: 10.1145/3133876
record: crossref:10.1145/3133876 (arxiv:1602.00602, v6)
fulltext: https://arxiv.org/abs/1602.00602 (local copy is the arXiv draft dated October 2017)
local: /home/tux/graphlab/papers/measurement/2017-barrett-vm-warmup.pdf sha256:e26ae78a4f31f4f499020a08b2edeab615b5447b6eacadab4893c3aca72f5336
read: partial
read_parts: [abstract, §1, §3 (benchmarks, VMs, hardware, Krun), §4 (outliers, changepoints, classification), §5 results text (Tables 1-2 described; table cells garbled in extract), §7 threats (APERF/MPERF), §9.1.2; appendix skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [kalibera-2013-rigorous, georges-2007-rigorous]
cited_by: [traini-2023-steadystate, chen-2016-robust]
```

**Problem and contract.** Do JIT VMs (and a C baseline) reach a steady state of peak
performance after warm-up? Hypothesis H1 (they do) is tested on 6 small benchmarks (binary
trees, spectralnorm, n-body, fasta, fannkuch redux, Richards), 2000 in-process iterations x
30 process executions, on GCC 4.9.3 (C) and Graal, HHVM, JRuby+Truffle, HotSpot, LuaJIT,
PyPy, V8; machines Xeon E3-1240 v5 and i7-4790 (Debian 8) and i7-4790 (OpenBSD 6.0),
turbo boost and hyper-threading off.

**How it works.** Krun (§ 3.5) controls the machine: reboot before every process
execution, 3-minute wait, then wait until all temperature sensors return to the
first-boot base (+-3 C, abort after 1 h), governor `performance`, fixed ulimits, dmesg
checks. § 4: outliers flagged by a Tukey rule in a sliding window, then PELT changepoints (R cpt.meanvar, penalty 15 log n) on each
run sequence; classify each process execution as flat, warmup, slowdown or no steady state;
a <VM, benchmark> pair is consistent if all 30 executions agree. § 7: APERF/MPERF ratio of
every active core must lie in 1 +- 0.03.

**Results, with their conditions.** 3,660 process executions, 7.32 M iterations.
- § 1 / Table 1: "Only 30.0-43.5% (depending on the machine and OS combination) of <VM,
  benchmark> pairs consistently reach a steady state of peak performance"; 'bad'
  inconsistent is the largest class on Linux1240v5 (43.5%), 70.0% on OpenBSD.
- C is not exempt: App. C.4 shows a C binary-trees process execution with no steady state
  (Table 2 cells not legible in my extract).
- § 7: of 5,520,000 in-process iterations on the two Linux machines, 225 (0.004%) failed
  the APERF/MPERF check; 216 (98%) were also caught as outliers.
- § 9.1.2, Fig. 11 (bootstrap over n of 30 executions): diminishing returns begin at
  n = 6; "very similar results ... with just 10 process executions and all but identical
  results with 15".

**Limits.** Microbenchmarks; single-threaded; turbo off (unlike our runs); reboots per
process are not affordable in our windows.

**Takeaways for Everygraph.**
1. Correction to sota-measurement.md § 2: "all but identical at 10" is wrong; it is "very
   similar" at 10 and "all but identical" at 15 (§ 9.1.2).
2. Frequency and temperature: the harness records governor and boost but not EPP, the
   scaling driver, effective frequency or temperatures (crates/everygraph-bench/src/harness/
   machine.rs). Add per repetition: k10temp Tctl and NVMe temperature at start and end
   (hwmon, no root); a "return to base +- 3 C" wait in the settle window (Krun's rule);
   effective frequency = cycles / task-clock of the child via perf_event_open (allowed at
   perf_event_paranoid = 2 for own processes, user space) - turbo is on for us, so use it
   as a recorded covariate and a disturbance flag, not a 1 +- 0.03 rule.
3. Warm-up: our repetitions are processes with few kernel iterations; a full changepoint
   analysis is overkill. Record every in-process iteration and flag cases whose first
   counted repetition or iteration is a changepoint-like outlier.

**Safe claims and do-not-claim.** Safe: "30-43.5% of VM/benchmark pairs reached a
consistent steady state (Barrett et al. 2017)". Do not say AOT-compiled code is immune
(the C rows were not all flat), nor that 10 processes are always enough.

**Citation leads.** Killick et al. 2012 (PELT); Killick-Eckley 2014 (R changepoint); Eckley et al. 2011; the Krun tool;
Traini et al. 2023 (steady state in JMH); Bolz-Tereick/Tratt follow-ups.

**Decision proposed.** adopt: temperature and effective-frequency recording with a
temperature settle rule; adopt the correction; defer changepoint analysis.

## beamer-2015-gap

```yaml
title: The GAP Benchmark Suite
authors: Scott Beamer, Krste Asanović, David Patterson
year: 2015
venue: arXiv technical report (v4, 16 May 2017)
arxiv: 1508.03619
record: arxiv:1508.03619 (v4)
fulltext: https://arxiv.org/pdf/1508.03619v4
local: /home/tux/graphlab/papers/measurement/2015-beamer-gap.pdf sha256:7a84108f196fcfc570432ea1fb4e35ae3f713bf06026c5a839f5a48d60228c16 (txt: /home/tux/graphlab/papers/measurement/txt/2015-beamer-gap.txt)
code: https://github.com/sbeamer/gapbs (not read for this card)
read: full
read_parts: [§1, §2.1 kernels and correctness, §2.2 graphs, §2.3 measurement rules, Table 1, §3 reference code and verifiers, App. A]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Problem and contract.** A written specification for shared-memory graph benchmarks: six
kernels (BFS, SSSP, PR, CC, BC, TC), five graphs (twitter, web sk-2005, road USA, kron and
urand at 2^27 vertices), and rules for what is timed. The spec is separate from the C++/OpenMP
reference code; any conforming implementation may be compared (§1).

**Run rules (what is timed).** §2.3:
- Load and build are not timed; each trial may assume the graph is loaded.
- Everything else is timed: data structures other than the graph, solution allocation,
  any graph conversion or relabelling for one kernel, and mapping outputs back to
  original labels.
- The graph is the only thing reused between trials: "the purpose of repeated trials is to
  measure variance, not to amortize optimizations."
- One layout for all kernels; a layout change that helps only one kernel is illegal. Removing
  duplicate edges and self-loops, and reordering neighbours, are legal.
- One implementation per kernel for all graphs. Topology-specific choices must be a hybrid
  with a runtime heuristic inside the timed region. No per-graph parameters except Δ for
  SSSP; per-platform parameters are allowed.
- Trials (Table 1): BFS and SSSP 64 trials from 64 sources; BC 16 trials of 4 sources; PR and
  CC 16; TC 3. Sources are random non-zero-degree vertices from a deterministic selector.
- SSSP weights for unweighted graphs: uniform integers 1–255 from deterministic code.
- 32-bit vertex ids and outputs allowed; > 2^32 edges must work.

**Verification.** Property checks where many answers are right: BFS parent tree (source is
its own parent, edge exists, depth[parent] = depth − 1, via a serial BFS); CC labels by one
traversal per label. Comparison with a different serial algorithm for SSSP (Dijkstra), BC
(another Brandes) and TC. PR is correct if one more classic iteration changes the scores by
an L1 sum < 1e-4 (§2.1, §3).

**Limits.** The spec does not say which statistic to report (mean, median, distribution) or
how to show variation; it fixes only trial counts. No machine-state rules (frequency, SMT,
NUMA, warm-up, page cache). Load and build time are out of scope, which hides the cost that
dominates single-use runs. §3 claims floating-point SSSP has "no concerns about numerical
reproducibility" because sums follow the path order; two equal-weight paths can still round
differently, so this holds for the integer weights it prescribes, not in general (my
reading). The graph set is from 2015; road is the only high-diameter graph.

**Takeaways for Everygraph.**
1. m8-03 already uses 64 seeded non-zero-degree sources and charges relabelling to the
   kernel. Add two GAP rules to the written protocol: "only the graph is reused between
   trials; solution buffers are allocated inside the timed region" and "one code path and
   parameter set for all graphs; any adaptive choice is timed". Cheap test: a run where the
   second trial is faster than the first by more than the A/A spread flags reuse.
2. Our result hash (bit-identical) is stronger than GAP's verifiers, but GAP's property
   checks still work when we compare against other tools that return a different valid BFS
   tree; keep both in m8-03 rows.
3. Report what GAP leaves out: load/build time (T_l) next to kernel time, and a CI, as
   m8-03 plans. Use GAP's PR tolerance definition when comparing to GAP numbers.

**Safe claims and do-not-claim.** Safe: "we follow GAP's timing rules (load excluded,
per-kernel conversion included, 64 sources)". Do not write "GAP-compliant" unless every rule
above holds, including no per-graph parameters.

**Citation leads.** Beamer's thesis (2016) and workload characterization (IISWC 2015); Graph
500 rules; Graphalytics (iosup-2016-graphalytics); GAIL metric.

**Decision proposed.** adopt (two rules into the m8-03 protocol).

## beyer-2019-reliable

```yaml
title: "Reliable benchmarking: requirements and solutions"
authors: Dirk Beyer, Stefan Löwe, Philipp Wendler
year: 2019
venue: International Journal on Software Tools for Technology Transfer 21(1), 1–29 (online 2017)
doi: 10.1007/s10009-017-0469-y
record: crossref:10.1007/s10009-017-0469-y
fulltext: https://www.sosy-lab.org/research/pub/2019-STTT.Reliable_Benchmarking_Requirements_and_Solutions.pdf (authors' copy; the Springer PDF answered with an anti-bot page)
local: /home/tux/graphlab/papers/r7-trust/2019-beyer-reliable.pdf sha256:80ead7af01e53fac377e6d7035f7a9c452be6877151796bc1deec3857a68df0d
code: https://github.com/sosy-lab/benchexec (not read)
read: partial
read_parts: [abstract, §1, §2 (six requirements: measure and limit resources, terminate, assign cores, NUMA, swapping, isolation), §4.3–4.5 (hyper-threading, shared caches and bandwidth, Turbo Boost); not read: §3, §4.6–4.8, §5–6 (cgroups, namespaces, BenchExec), §7–8]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Why this work.** Found by the citation graph (r7-trust-seeds-measurement). The
requirements list of the tool used by SV-COMP; a check of our harness's resource rules.

**Problem and contract.** Measure CPU time, wall time and peak memory of tool runs
reliably on Linux, with limits, isolation and core assignment.

**Results, with their conditions.** (§2, §4; one Intel machine of 2015)
- Peak memory is "the peak size of all memory pages that occupy some system resources":
  not the address space, not the heap, not RSS (which misses swapped pages); with
  children, counted once. On Linux only cgroups give this reliably (abstract, §2.1.2).
- Two runs on the two hyper-threads of one core needed 53% more CPU time than on two
  physical cores (§4.3). Eight parallel runs on one CPU raised CPU time 22% from shared
  caches and memory bandwidth, and 39% with Turbo Boost on (§4.4–4.5).

**Limits.** Verification tools, mostly single-threaded runs; old hardware; we did not read
the cgroups and BenchExec sections.

**Takeaways for Everygraph.**
1. Level with our rules: memtest counts requested bytes, and data-loading runs go under
   `systemd-run` with `MemoryMax` (cgroups, CLAUDE.md § 7); no change.
2. For the fingerprint (m1-21, m3-26): record SMT state and the turbo/boost setting with
   every result, since both move CPU time by tens of per cent when threads share a core or
   a socket.

**Safe claims and do-not-claim.** Safe: "hyper-thread sharing cost 53% more CPU time in
their test (Beyer et al., §4.3)". Do not transfer the percentages to our machine.

**Citation leads.** BenchExec; the SPIN 2015 preliminary version.

**Decision proposed.** keep (confirms our cgroup rule); add SMT and boost state to the
fingerprint.

## blelloch-2012-internal

```yaml
title: Internally deterministic parallel algorithms can be fast
authors: Guy E. Blelloch, Jeremy T. Fineman, Phillip B. Gibbons, Julian Shun
year: 2012
venue: PPoPP '12, 181–192
doi: 10.1145/2145816.2145840
record: openalex:W1979201594
fulltext: local copy (kernels review)
local: /home/tux/graphlab/papers/kernels/2012-blelloch-internally-deterministic.pdf sha256:64e6a0dafec7593150d6c1c688a4e066640b51d180738a60cf0be65422d3f126
read: full
read_parts: [§1–7, Fig. 3–6, Tables 1–3]
retrieved: 2026-11-30
area: r7-trust
cites: [bocchino-2009-default]
cited_by: [shun-2014-phaseconcurrent, nguyen-2014-dig, gottesburen-2022-deterministic, arteaga-2014-bitrep]
```

**Problem and contract.** Defines the levels (§1): data-race free; *external determinism*
(determinate: same output for the same input, executions may differ); *internal
determinism* (for any input there is a unique trace: the dependence DAG with every
operation, argument and return value, at a chosen abstraction level, §2); functional;
synchronous. Claim: internally deterministic algorithms are natural and fast. Pseudo-
random numbers are allowed if derived from a seed that is part of the input (§2).

**How it works.** Nested fork-join; logically parallel operations on shared state must
commute and be linearizable (Steele 1990). Building blocks (§3): priority write (writeMin),
priority reserve/check, a history-independent hash table, disjoint sets with an
asymmetric link. *Deterministic reservations* (§5.2, Fig. 3) parallelize greedy loops:
in rounds, take a prefix of the remaining iterates in priority order; reserve phase
(priority-reserve on what the iterate touches), commit phase (commit if the reservation
held), failed iterates retry next round. Deterministic if the prefix size is chosen
deterministically; prefix size trades failed work against parallelism (§5.2). BFS:
priority write picks the parent; frontier keeps sequential queue order (§5.3).

**Results, with their conditions.** 32-core Nehalem X7560 (4 sockets), 64 hyperthreads,
Cilk++, median of 3; graphs: random (10^7 n, 5·10^7 m), rMat (2^24 n, 5·10^7 m), grids.
Table 2 (weighted average seconds, 1 thread / 64 threads):
| problem | deterministic | non-det. comparator | det ÷ non-det at 64 thr |
|---|---|---|---|
| BFS | 7.136 / 0.314 | ndBFS 5.4 / 0.28 | 1.12× (1.32× at 1 thr) |
| MIS | 0.782 / 0.054 | ndMIS 1.649 / 0.056 | 0.96× (det faster) |
| spanning forest | 6.016 / 0.326 | Galois-ST 12.39 / 1.136 | 0.29× (other algorithm) |
| MSF (Kruskal) | 14.666 / 0.785 | serial 8.41 | 1.7× serial at 1 thr |
| sample sort | 2.812 / 0.089 | stlParallelSort 3.606 / 0.151 | 0.59× |
| remove duplicates | 1.034 / 0.042 | serial 0.882 | — |
Spanning forest prefix = 0.02|E|, < 10% failed reservations (§5.3). Speedups mostly > 16.

**Limits.** Comparisons are often against a different algorithm (the Galois codes),
which Nguyen et al. 2014 criticize (nguyen-2014-dig §5.3). No community detection,
label propagation, coloring or k-core. No floating-point reductions. 2012 hardware.

**Takeaways for Everygraph.**
1. Vocabulary for question (3): our ADR 0014 promise is *external* determinism of the
   output (bits), held across threads, budgets and regimes; our Leiden is close to
   *internal* determinism per sub-round (decisions against frozen state, commutative
   integer commits). Use these terms in ADR 0014 and cite this paper and Bocchino 2009.
2. Unique-answer kernels need only external determinism and cost nothing extra if the
   output is canonical (BFS levels, WCC partition labelled by smallest id, k-core
   numbers, triangle counts). Choice-bearing outputs need a priority rule: BFS *parent*
   by writeMin (cost 1.12× here), spanning forest and MIS by deterministic reservations
   (≈ 1× or faster). Greedy coloring fits deterministic reservations or Jones–Plassmann
   with seeded priorities (not in this paper).
3. Deterministic reservations is the same shape as our sub-rounds: a prefix of a
   priority order, reserve against frozen state, commit what holds. Their prefix rule
   (fixed fraction of the remaining work) is a cheaper knob than our fixed count of
   sub-rounds per level (level.rs: clamp(next_pow2(n_level/65,536), 4, 1,024)).

**Safe claims and do-not-claim.** Safe: "for BFS, MIS, spanning forest and sorting,
internally deterministic algorithms ran within 1.12× or faster than non-deterministic
ones on 32 cores (Blelloch et al. 2012)". Do not claim this for local-moving
community detection: it was not studied.

**Citation leads.** Steele 1990 POPL (commutativity and determinacy); Shun et al. 2012
SPAA greedy MIS/matching (kernels/2012-blelloch-greedy-mis.pdf); PBBS; Leiserson et al.
2012 DotMix; Bocchino et al. POPL 2011 (safe nondeterminism).

**Decision proposed.** adopt (terminology in ADR 0014; priority-write/reservation
patterns for future kernels with choices: BFS tree, spanning forest, coloring).

## bocchino-2009-default

```yaml
title: Parallel Programming Must Be Deterministic by Default
authors: Robert L. Bocchino Jr., Vikram S. Adve, Sarita V. Adve, Marc Snir
year: 2009
venue: 1st USENIX Workshop on Hot Topics in Parallelism (HotPar '09), 6 pages
doi: none
record: s2:756940aa22386c473e2eda967b6579c988f2e0da
fulltext: https://www.usenix.org/legacy/event/hotpar09/tech/full_papers/bocchino/bocchino.pdf
local: /home/tux/graphlab/papers/r7-trust/2009-bocchino-deterministic-default.pdf sha256:25e87bfc2f9ff8c9bbe4fd92faeb4e20851103b364b5961c80bc219e044ccb51
read: full
read_parts: [§1–7]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [blelloch-2012-internal, nguyen-2014-dig, gottesburen-2022-deterministic, arteaga-2014-bitrep]
```

**Problem and contract.** A position paper. A parallel program is deterministic if "for
a given input, every execution of the program produces identical externally visible
output" (§2). A model is deterministic by default if deterministic behavior is
guaranteed unless the programmer explicitly uses nondeterministic constructs.

**How it works (the argument).**
- Benefits (§2): reason about the program without interleavings; debug and test as
  sequential code; incremental parallelization; composition of deterministic parts.
- Costs are "not fundamental" (§2): static checks remove most runtime overhead; where
  speed needs internal nondeterminism, hide it behind an interface with deterministic
  external behavior (§4.2.1 "local nondeterminism": associative reductions, set inserts,
  connected components).
- Explicit nondeterminism (§5): constructs such as `foreach_nd` for algorithms with many
  acceptable answers, e.g. "graph clustering" and branch-and-bound; such code must be
  isolated so the rest stays deterministic.
- Mechanisms (§3–4): effect systems (Deterministic Parallel Java), runtime checks or
  speculation as fallback, encapsulated unsound operations.

**Results, with their conditions.** None; no measurements.

**Limits.** Language-level view; floating-point reassociation is not mentioned (their
"associative reductions" example is exactly where floats break the claim). No cost data.

**Takeaways for Everygraph.**
1. ADR 0014 is this paper's principle applied to a graph engine: deterministic default,
   `deterministic=False` (`fast`) as the explicit opt-in. Cite it as the origin of
   "deterministic by default" in ADR 0014 and the docs.
2. Their example of acceptable nondeterminism is "graph clustering": the mainstream view
   in 2009 put community detection on the nondeterministic side. Our choice to make
   Leiden deterministic by default goes beyond the paper; the price must stay stated
   (ADR 0014 already does: 2.4–3.0× at 16 threads).
3. Their "local nondeterminism behind a deterministic interface" is what our edge map
   does: threads finish in any order, but reductions run over fixed blocks and exact
   accumulators. Floats are the exception they missed; R4–R6 cover it.

**Safe claims and do-not-claim.** Safe: "deterministic-by-default parallel programming
was argued by Bocchino et al. (HotPar 2009)". Do not cite it for cost: it has no data.

**Citation leads.** Lee 2006 "The problem with threads"; Bocchino et al. OOPSLA 2009
(DPJ type and effect system); Bocchino et al. POPL 2011 (safe nondeterminism); Devietti
et al. DMP 2009; Olszewski et al. Kendo 2009.

**Decision proposed.** adopt (citation in ADR 0014 and docs; nothing to build).

## bornholt-2016-ferrite

```yaml
title: Specifying and Checking File System Crash-Consistency Models
authors: James Bornholt, Antoine Kaufmann, Jialin Li, Arvind Krishnamurthy, Emina Torlak, Xi Wang
year: 2016
venue: ASPLOS 2016
doi: 10.1145/2872362.2872406
record: crossref:10.1145/2872362.2872406
fulltext: author copy taken by the earlier review (papers/testing)
local: /home/tux/graphlab/papers/testing/2016-bornholt-ferrite.pdf sha256:cef3876c6169527e29dc8032df8236b27d04ce49ff2e8ef653918cab242db148
read: partial
read_parts: [abstract, §1–2, §3 litmus tests (PA, implied-directory-fsync, ARVR, ACVR), §3.5 results (Fig. 3)]
retrieved: 2026-11-30
area: r7-trust
cites: [pillai-2014-alice]
cited_by: []
```

**Problem and contract.** State a file system's crash guarantees precisely, the way
memory models are stated: litmus tests plus formal (axiomatic or operational) models,
checked by enumeration and SMT. Ferrite runs litmus tests on real file systems and can
synthesize the fsyncs a program needs.

**How it works.** A litmus test has an initial part, a main body, and a predicate over
the crash state (`exists?`). Ferrite records block-level I/O of the real file system and
enumerates crash states that the I/O allows (§3, §5).

**Results, with their conditions.** Fig. 3 (Linux 4.1, FreeBSD 10.2, default
configurations): **prefix-append (PA) fails on ext4 data=ordered**, f2fs and ufs2 — after
appending 2500 "a" then 2500 "b", a crash left a 4096-byte file: 2500 "a" and 1596 NULs
(size persisted before data). **Atomic replace-via-rename** without fsync is not
guaranteed by most file systems; **atomic create-via-rename** (destination new) is not
guaranteed even where replace is (ext4's `auto_da_alloc` heuristic covers replace only).
Implied-directory-fsync is tested as its own litmus test.

**Limits.** Default mount options only; enumeration of one recorded trace; 2015 kernels.

**Takeaways for Everygraph.**
1. Our reader trusts the TOC's offsets, never the file length (spec § 7 "Length and
   padding"), so PA's out-of-thin-air zeros after a crash are harmless: they lie past the
   committed end and the header that would point to them is written only after a sync.
   Covered by `a_commit_after_an_abandoned_tail_overwrites_it_and_cuts_it_off`
   (`tests/container.rs` l. 696).
2. Every rename we do must be preceded by fsync of the file (create-via-rename is
   **not** atomic without it) and followed by fsync of the directory. `persist` documents
   "the caller has made the file's content durable first" (`sink.rs` l. 484) — a
   precondition, not a check. Cheapest guard: `persist` takes a token that only a
   finished `Writer::commit` (or an explicit `sync_all`) returns, so the type system
   enforces the order (same idea as Challenge 11's typestate).
3. Litmus tests are the right form for the m2-13 resume protocol: write each guarantee
   ("a phase marked done in the manifest has its files whole") as a litmus predicate
   over the ALICE-style model (pillai-2014-alice takeaway 2).

**Safe claims and do-not-claim.** Safe: "ext4 data=ordered can persist a file's size
before its data (Ferrite, 2500 'a' + 1596 NULs)". Do not claim rename is atomic across
crashes on Linux without fsyncs.

**Citation leads.** Chidambaram et al. "Consistency without ordering" (FAST 2012);
Pillai et al. ALICE; FSCQ (SOSP 2015); Yggdrasil (OSDI 2016).

**Decision proposed.** adopt takeaway 2 (typed precondition) and 3 (litmus form for
resume); 1 is already level.

## bratus-2017-parser

```yaml
title: "Curing the Vulnerable Parser: Design Patterns for Secure Input Handling"
authors: Sergey Bratus, Lars Hermerschmidt, Sven M. Hallberg, Michael E. Locasto, Falcon D. Momot, Meredith L. Patterson, Anna Shubina
year: 2017
venue: ";login: The USENIX Magazine 42(1), Spring 2017, pp. 32–39 (magazine, editor-reviewed, not refereed)"
doi: none
record: s2:76032a3c02e77bf979312b5c25d65ba9fc36c8e7 (DBLP journals/usenix-login/BratusHHLMPS17)
fulltext: https://www.usenix.org/system/files/login/articles/login_spring17_08_bratus.pdf
local: /home/tux/graphlab/papers/r7-trust/2017-bratus-vulnerable-parser.pdf sha256:5b260989468af438782058e72400177a6d4993192cb0bfc5facf72650fed0936
read: full
read_parts: [whole article: anti-patterns, Recognizer pattern (Fig. 1), Most Restrictive Input Definition, parser combinators (Hammer, DNP3 example), Unparser pattern (Fig. 2)]
retrieved: 2026-11-30
area: r7-trust
cites: [sassaman-2013-langsec]
cited_by: []
```

**Problem and contract.** Why input-handling code is where exploits live, and three
design patterns that make it predictable: Recognizer, Most Restrictive Input Definition,
Unparser. "Trustworthy input is input with predictable effects."

**How it works.** Anti-patterns named: (1) input too complex to predict; (2) checking
nested structures with regular expressions; (3) **context sensitivity** — nested objects
each with a length field: all lengths must agree with each other and with the message,
"a quadratic number of checks"; Heartbleed (inner length not checked against the record),
GnuTLS CVE-2014-3466 (three nested lengths), OpenSSH 3.3 (option lengths overflowed an
allocation-size integer); (4) transformation before validation (XML entities: "billion
laughs", XXE); (5) the **shotgun parser**, where checks are spread through the code and
logic uses data before it is fully checked. Recognizer pattern (Fig. 1): a parser built
from the grammar accepts or rejects the whole input and only then calls the handler with
typed objects. Most Restrictive Input Definition: subset the format, remove variability.
Parser combinators (Hammer) write the grammar as code; the parser is also the constructor.

**Results, with their conditions.** Experience report (a DNP3 parser), not a measured
study. Counts quoted from keyword searches: 850 XML-related CVEs (216 XXE) vs 96 for JSON;
95 ASN.1 CVEs, 45 BER vs 26 DER.

**Limits.** No evaluation; CVE counts are crude keyword counts; the patterns cost
expressiveness ("you give up attempting to accept arbitrarily complex data").

**Takeaways for Everygraph.**
1. Rule R-recognize (`.eg`, `.egmap`, columns): validate the whole structure that a
   pointer graph depends on before any handler uses it. The container already does this
   for the TOC (spec § 7 list: every entry, name, overlap, provenance index checked before
   trust) and keeps section *content* for `verify` — the boundary is explicit. Test that
   proves it: container fuzz mode 2 asserts `verify` deep and `verify_all` agree
   (`fuzz_targets/container.rs`), i.e. two recognizers accept the same language.
2. Rule R-lengths: every length field is checked against the enclosing length **before**
   it is used (Heartbleed class). `.eg`: names length vs TOC length (done). Parquet (m2-06):
   arrow-rs #6255 (open since 2024) — column-chunk `byte_range` not checked against the
   file; #10921 (arrow-ipc) — a footer block's declared body length is zero-filled
   (44 TB request) before reading. Our wrapper must check every offset+length against the
   file length itself, before calling the crate.
3. Shotgun parsing is the risk in the text reader (options × dialects × compression).
   No change proposed; keep the line cap and typed errors.
Cost: none for rules 1–2 in `.eg`; Parquet wrapper checks are a few lines per field.

**Safe claims and do-not-claim.** Safe: "nested length fields make a format context-
sensitive and are a recurring exploit source (Heartbleed, GnuTLS, OpenSSH examples in
Bratus et al. 2017)". Do not cite the CVE counts as measured rates.

**Citation leads.** Sassaman et al. 2013 (IEEE Systems Journal); Nail (OSDI 2014);
Hammer; Momot et al. "The seven turrets of Babel" (SecDev 2016); LangSec workshop
papers (IEEE S&P workshops 2014–2025); Rust `nom`/`winnow`.

**Decision proposed.** adopt R-recognize and R-lengths as reader rules (doc text in
SECURITY.md or a reader ADR); no tool adoption.

## brisebarre-2025-correctrounding

```yaml
title: Correctly Rounded Evaluation of a Function: Why, How, and at What Cost?
authors: Nicolas Brisebarre, Guillaume Hanrot, Jean-Michel Muller, Paul Zimmermann
year: 2025
venue: ACM Computing Surveys 58(1), article 27 (HAL cover sheet: 2026, 58(1))
doi: 10.1145/3747840
record: openalex:W4392090332 (OA status hybrid; HAL hal-04474530)
fulltext: owner download of the HAL copy hal-04474530v4 (CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r7-trust/2025-brisebarre-correctrounding.pdf sha256:b311af59f4a1a0f88b7e00605687f71b92754fbe56ff2314f65ee814adc7897e
read: full
read_parts: [§1–§3, §4.1 and §4.5 in full; §4.2–§4.4 and §5.1 (the table maker's dilemma theory, worst-case searches) read for their conclusions, proofs skimmed; §5.2, §6, §7, conclusion in full; Table 5 checked with pdftotext -layout]
retrieved: 2026-11-30
area: r7-trust
cites: [gladman-2026-libm]
cited_by: []
```

**Problem and contract.** Should a floating-point standard *require* correctly rounded
(CR) elementary functions, and what does it cost? A survey by authors of CRLibm and
CORE-MATH, arguing yes.

**How it works.**
- Why (§3): validation and portability need an unambiguous specification. An error bound
  (say 0.501 ulp) is not enough for reproducibility, defined after Ahrens et al. as bitwise
  identical results across runs and hardware; only one result per (function, rounding,
  format, input) works, and the only defensible one is the correctly rounded value.
- How (§4): Ziv's strategy — a fast approximation with a cheap rounding test, and more
  accurate paths only when the test fails; the table maker's dilemma (how much accuracy
  the hardest inputs need) is solved by worst-case searches: exhaustively in binary32 in
  hours, with lattice methods (BaCSeL) in binary64.
- Cost (§5.2): the fast path needs about p + 10 correct bits so the slow path runs with
  probability around 10⁻³; average latency then matches non-CR libraries. Vector (SIMD)
  versions are harder: one slow lane slows all lanes; "we are not aware of any publications
  … on correctly rounded vector functions". Disabling the rounding test gives a faster,
  non-CR function.
- Limits (§6): binary128 and bivariate functions (pow, atan2, hypot) only near 1 or in
  limited ranges; sin/cos worst cases in binary64 known only for |x| < 2^11; CR can break
  range properties (asin(1) > π/2 in double-extended).

**Results, with their conditions.** Table 5: reciprocal throughput in cycles, binary64,
Xeon Silver 4214 — cos: CORE-MATH 57.6, glibc 2.40 40.4, Intel 15.4, LLVM 32.5; exp: 15.5,
11.6, 9.4, 18.5; log1p: 21.7, 21.8, 17.4, 29.9; pow: 51.4, 38.8, 32.3, 34.1 (LLVM pow not
CR); hypot: 21.4, 29.6, 22.7, 209.9. Non-CR figures are glibc and Intel. "Within a factor
of two of the GNU libc and/or the Intel library" (§7). State in February 2025: CORE-MATH
covers all C23 binary32 and binary64 functions except compound and lgamma; LLVM libc all
binary32 except erfc and 14 binary64 functions; glibc has integrated about 25 CORE-MATH
binary32 functions; glibc removed IBM MathLib's slow path because pow could take up to
440,000 cycles.

**Limits.** An advocacy survey by the library authors; performance from one CPU; no
vector numbers.

**Takeaways for Everygraph** (question 5; ADR 0014). The full read confirms the card's
earlier position and gives it primary sources:
- One pinned implementation is enough for our own bit-identical promise. CR is the only
  way to match *other* libraries bit for bit and to change the implementation without
  changing results (§3.1–3.2).
- The scalar cost is small (Table 5: within 2× of glibc, sometimes faster), so adopting CR
  functions one by one as they reach the pinned pure-Rust `libm` is cheap for scalar code.
- Our hot transcendental loops (layout forces, HyperBall estimators) may be vectorized;
  there CR has no published solution, and a CR function used in a SIMD loop either forces
  scalar code or keeps a branch per lane. Measure before adopting CR in those loops.
- Keep arguments of sin/cos small (|x| < 2^11) in any code whose bits we promise.
- Where: ADR 0014 note; r7 synthesis row "Transcendentals". Cost: none now. Test: an A/B of
  the layout kernel with the pinned `libm` against a CR replacement for its functions.

**Safe claims and do-not-claim.** Safe: "correctly rounded binary64 functions ran within
2× of glibc and the Intel library on one Xeon (Table 5)"; "no correctly rounded vector
functions were published by 2025 (§5.2)". Do not claim CR is free in SIMD code.

**Citation leads.** CORE-MATH (Sibidanov, Zimmermann, Glondu, ARITH 2022); Lim and
Nagarakatte RLIBM (PLDI 2021, POPL 2022); Ahrens, Demmel, Nguyen 2020 (reproducible sums).

**Decision proposed.** adopt as the source for question 5's position (one pinned libm;
CR one function at a time; measure before CR in vector loops).

## bulej-2020-duet

```yaml
title: "Duet benchmarking: improving measurement accuracy in the cloud"
authors: Lubomir Bulej, Vojtech Horky, Petr Tuma, Francois Farquet, Aleksandar Prokopec
year: 2020
venue: ICPE '20 (ACM/SPEC International Conference on Performance Engineering), pp. 100-107
doi: 10.1145/3358960.3379132
record: crossref:10.1145/3358960.3379132 (arxiv:2001.05811)
fulltext: https://arxiv.org/abs/2001.05811 (v2)
local: /home/tux/graphlab/papers/measurement/2020-bulej-duet.pdf sha256:0d444a081b0ca28410d285cceff5e9763c3fafaa261e10f82c822fc65ea39abe
read: full
read_parts: [§1-6, Table 1, Fig. 1-6, appendix tables (relative 99% CI widths per benchmark and platform)]
retrieved: 2026-11-30
area: r7-trust
cites: [abedi-2017-rmit, laaber-2019-microbenchmarking, maricq-2018-variability, kalibera-2012-effectsize]
cited_by: []
```

**Problem and contract.** On shared cloud VMs, interference hits A and B at different times,
so A/B ratios are noisy. Duet runs A and B at the same time, each on one of two vCPUs,
started together by a shared-memory barrier, so interference hits both; the paired ratio
cancels it.

**How it works.** § 3: paired samples s_{r,i} = x_{r,i} / y_{r,i}; geometric mean per run,
grand geometric mean over runs; percentile bootstrap (10,000 replicates) drawing per-run geometric means with replacement - resampling at the run level only. Winsorization of at most one value per run.
Compared against the standard method: a 99% bootstrap CI of the difference of means of
separately run A and B. Runs: ~20-100+ per workload, random samples of 10 runs used.
Workloads: SPEC CPU2017 rate (23) and ScalaBench/DaCapo (20).

**Results, with their conditions.**
- Table 1 (geomean reduction of relative 99% CI width, duet vs standard, public clouds):
  ScalaBench 2.3x (m5.large) to 12.5x (GitLab CI), average 5.03x; SPEC CPU2017 23.8x to
  82.4x, average 37.4x.
- § 4.2 RQ2: shuffling the pairing (destroying synchronisation) removes most of the gain.
- § 4.3 RQ3, Fig. 5: on a private Proxmox cloud, shuffling matters with a competing SPEC
  JBB load and has "almost no effect" without it - so the gain comes from shared-resource
  interference.
- § 4.4 RQ4, Fig. 6: synthetic A/B with a true ratio 2.0 measured close to 2.0; slightly
  lower under memory-bandwidth contention.
- Fig. 1: min-max range ~16% of the mean on an idle bare-metal server vs ~150% in the cloud.

**Limits.** Each workload gets one core; A and B compete with each other for caches and
memory bandwidth (RQ4 shows a small bias); the bare-metal rows in the appendix are a
reference, not a duet-vs-standard test on bare metal.

**Takeaways for Everygraph.**
1. Correction to sota-measurement.md § 2/§ 6: "no gain on idle bare metal (RQ3)" is not what
   RQ3 tested; RQ3 compared idle and loaded hosts of a private cloud. The conclusion (no
   reason to use duet on our quiet host) still holds by inference.
2. Do not adopt duet for engine kernels: our cases use all 16 cores; halving them changes
   the workload. Interleaved rounds remain the design.
3. Their paired-ratio estimator over runs (geometric mean per run, bootstrap over runs) is a
   good model for our `--compare-by` within interleaved runs: pair A and B of the same
   round, take log-ratios, bootstrap over rounds. It uses the pairing that our independent
   two-sample bootstrap (stats.rs `ratio_interval`) throws away. Test: on an interleaved A/A
   run, compare CI widths of paired vs unpaired.

**Safe claims and do-not-claim.** Safe: "synchronised duet runs narrowed 99% CIs 5.03x
(ScalaBench) and 37.4x (SPEC CPU2017) on average on cloud VMs (Bulej et al. 2020, Table 1)".
Do not claim duet helps (or was shown useless) on bare metal.

**Citation leads.** Bulej et al. 2017 (stochastic performance logic); Horky et al. on
performance unit testing; Laaber et al. 2019; Abedi-Brecht 2017.

**Decision proposed.** reject duet for kernels; experiment with a paired-by-round ratio
estimator in `report --compare-by`.

## chen-2016-robust

```yaml
title: Robust benchmarking in noisy environments
authors: Jiahao Chen, Jarrett Revels
year: 2016
venue: arXiv preprint (cs.PF), 15 Aug 2016; no later version or journal reference in the arXiv record
arxiv: 1608.04295
record: arxiv:1608.04295
fulltext: https://arxiv.org/abs/1608.04295 (v1)
local: /home/tux/graphlab/papers/measurement/2016-chen-robust-benchmarking.pdf sha256:bff7960511b9bb113618cddfd61917a671aaa05ce16ee08413a06729dd393965
read: partial
read_parts: [abstract, §I-III (delay model, eq. 5-9, justification of the minimum, Fig. 2-4), §IV (Alg. 1, oracle function, Fig. 5), §V conclusion and benchmark list]
retrieved: 2026-11-30
area: r7-trust
cites: [barrett-2017-warmup, mytkowicz-2009-wrongdata]
cited_by: []
```

**Problem and contract.** Timing of short (ns-us) benchmarks under timer error and OS
jitter, for Julia's CI (BenchmarkTools). Model (§ III): measured time = true time + a sum
of non-negative delays; so noise only adds. Footnote 2: effects that speed a program up,
"such as frequency scaling", are assumed controlled (performance power profile).

**How it works.** Alg. 1 picks, per benchmark, the number of executions per measurement
(an "oracle" lookup table tuned so that the minimum converges), then repeats measurements
and uses the minimum as the location estimate (§ IV). Justification: under the additive
model the minimum is the least-biased estimator; its distribution across trials is
unimodal while the mean and median can be multi-modal (Fig. 3-4).

**Results, with their conditions.** Julia micro-benchmarks (sumindex, etc.); no CPU,
memory or OS is named in the text I read. Julia's CI ran > 1,300 benchmarks and caught
"dozens of serious performance regressions", defined as "a 30% or greater increase in a
benchmark's minimum execution time" (§ V).

**Limits.** Additive-delay model excludes boost, SMT and frequency coupling (which speed up
or slow down), multithreaded scheduling, and layout effects (a bias in every run, not a
delay); 30% is a coarse gate; no false-alarm rate reported; not peer reviewed.

**Takeaways for Everygraph.** The report shows median [x(j), x(n+1-j)]; at n = 6 the low end
is the minimum. That is enough; never gate on the minimum. Our kernels run seconds on 16 threads with turbo on: the
additive model does not hold, and the minimum is the run with the most favourable boost
and layout. Their 30% Julia threshold is a reminder that coarse gates are what min-based CI
systems can afford.

**Safe claims and do-not-claim.** Safe: "for short single-threaded benchmarks under an
additive-noise model, the minimum is a robust estimator (Chen-Revels 2016)". Do not cite it
as support for minimum-based comparisons of parallel kernels.

**Citation leads.** BenchmarkTools.jl documentation; Nanosoldier (Julia CI bot); Tsafrir
2007 (interrupt overhead).

**Decision proposed.** reject as a decision statistic; keep the minimum as a displayed
column.

## chen-2018-metamorphic

```yaml
title: "Metamorphic Testing: A Review of Challenges and Opportunities"
authors: Tsong Yueh Chen, Fei-Ching Kuo, Huai Liu, Pak-Lok Poon, Dave Towey, T. H. Tse, Zhi Quan Zhou
year: 2018
venue: ACM Computing Surveys 51(1), art. 4
doi: 10.1145/3143561
record: crossref:10.1145/3143561
fulltext: local copy already in the testing corpus (source recorded in docs/research/sota-testing.md)
local: /home/tux/graphlab/papers/testing/2018-chen-metamorphic-review.pdf sha256:530361c287c8eae9ae0ded762b9a6bcfb151fe9a576d6e25e7a8c57256a04786
read: partial
read_parts: [abstract, §1-3, §4.1 (state of the art, Challenges 1-2), §4.2 (Challenge 3), §5.1; §5.2-8 skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [segura-2016-survey]
cited_by: [zhuang-2023-gamera]
```

**Problem and contract.** A position review by the founders of MT: definitions (MR, source
and follow-up inputs, metamorphic group; §2.2), common misunderstandings (§3), evidence and
open challenges (§4-5). It has no taxonomy of relation patterns; it defers to Segura et al.

**How it works.** Definitions 1-4 (§2.2). An MR is a *necessary* property over several inputs
and outputs. Example 1 is a graph: |SP(G,a,b)| = |SP(G,b,a)| for an undirected shortest path.
Concept 1 (§3): a property of one execution (e.g. -1 ≤ sin x ≤ 1) is not an MR - in our terms,
the oracle's invariants are not metamorphic relations.

**Results, with their conditions.** Secondary, from cited studies:
- Liu et al. [55]: on six subject programs, an average of 3-6 diverse MRs revealed at least
  90% of the faults that an oracle could detect (§4.1). Mutants in small programs.
- Chen et al. [16]: in a gene-regulatory-network program, a real fault was found by the MR
  "add a zero-weight edge" (§4.1).
- Le et al. (EMI, [50]): one simple MR (delete code not executed on input I) found more than
  100 GCC/LLVM bugs, while Tao et al.'s earlier compiler MRs found 2: "the choice of MR has a
  significant impact" (§4.2).
- MT found 3 real faults in the Siemens suite, long used as a benchmark (§4.2).
- MT detects more faults than assertion checking at a slightly higher cost (§4.1, refs 41, 97).

**Limits.** The authors (Challenge 1): no comprehensive study; small subjects; contradictory
results on which MRs are good; MR selection guidelines are "qualitative" (Challenge 2). MRs
are tested, not proved; passing gives no guarantee (§5.1). The review argues for MT
from the authors' own work; the EMI comparison mixes two different tools and generators.

**Takeaways for Everygraph.**
1. *The oracle families.* The oracle README counts "invariants" and "identity across
   configurations" as families; by Chen's definitions the first is single-run checking and the
   second is differential testing (same input, several implementations). Only m3-16 adds true
   MRs. Say so in `oracle/README.md` to keep the "≥ 2 independent families" count honest.
2. *Zero-weight edges.* R11's "add a zero-weight arc u→v ⇒ d(v) ≤ d(u)" has independent
   support here (a real fault) and in GraphFuzz (yan-2025-graphfuzz). Keep R11 early.
3. *One simple, very different MR can dominate.* EMI's lesson: pick relations whose follow-up
   run takes very different internal paths (other chunking, other source, other regime).
   For us: run each relation's follow-up under a *different* configuration from the source
   run (e.g. source in memory, follow-up out-of-core), so one relation also exercises regimes.
   Cost: none beyond the plug-in harness.
4. *Proof direction (§5.1).* For integer kernels, an MR proved once (e.g. relabel
   equivariance by construction, "no kernel reads node ids except to break ties") turns tests
   into extrapolation. Not worth tooling; worth one line in the semantics spec per kernel.

**Safe claims and do-not-claim.** Safe: "a small number of diverse MRs approached an oracle's
fault detection in one study of six programs (Liu et al., cited by Chen et al. 2018)". Do not
claim that MRs replace references, or that the 90% figure holds for graph kernels.

**Citation leads.** Liu et al. TSE 2014 [55]; Le, Afshari, Su, EMI, PLDI 2014 [50]; Chen et
al. 2009 gene-network MT [16]; METRIC [25]; semi-proving [27, 29] (refs as numbered in the review).

**Decision proposed.** adopt (definitions and the "different execution" criterion); reword
the oracle README's family names.

## claessen-2000-quickcheck

```yaml
title: "QuickCheck: A Lightweight Tool for Random Testing of Haskell Programs"
authors: Koen Claessen, John Hughes
year: 2000
venue: ICFP 2000, 268-279
doi: 10.1145/351240.351266
record: crossref:10.1145/351240.351266 (s2:75d28729e96691eb85ae2b34e791473a24062ce5, marked CLOSED)
fulltext: http://web.archive.org/web/20070626203230/http://www.md.chalmers.se/~koen/Papers/quick.ps (authors' page, linked from https://www.cse.chalmers.se/~rjmh/QuickCheck/; converted with ps2pdf)
local: /home/tux/graphlab/papers/r7-trust/2000-claessen-quickcheck.pdf sha256:1644eee33af0e6b245d5f4715ba65fa0a9961c1b0d36932dd52db660aa7df81f
read: full
read_parts: [§1-7 (author preprint; layout differs from the ACM version, content assumed equal)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [loscher-2017-targeted, goldstein-2024-pbt, dutra-2023-formatfuzzer]
```

**Problem and contract.** Random testing of pure functions against properties written in the
host language. A property is a Boolean function of random inputs; 100 passing cases by
default. No coverage measure, no adequacy criterion (§6.1).

**How it works.** Type class `Arbitrary` gives a generator per type; combinators `oneof`,
`frequency`, `sized` (§3). Conditional properties `p ==> q` discard inputs that fail `p`,
up to 1,000 candidates (§2.3). `classify` and `collect` report the distribution of the inputs
actually tested (§2.4). The *size bound*: one global parameter every generator may read; it
grows from small to large over a run, so early tests are small and counterexamples tend to be
small (§3.2). No shrinking in this paper; Gill's `smaller :: a -> [a]` extension is reported as
a user contribution (§5.4). The Gen "monad" breaks the monad laws on seeds, holding only in
distribution (§6.4).

**Results, with their conditions.** Case studies, no quantitative evaluation (§5). Key
observations:
- Insertion into ordered lists with the precondition `ordered xs`: 49% of tested lists had
  length 0 and 32% length 1, because the precondition rejects long lists (§2.4).
- Unification: over 95% of tests that met the precondition had a variable as one term, so
  every property "passed" without real testing; a custom generator cut trivial cases to
  20-25% (§5.1.4, "A false sense of security").
- Errors found split "roughly evenly" between generators, specifications and programs (§6.6).
- In Lava, random *input sizes* found missing size cases that formal verification at fixed
  sizes had not covered (§5.2.5).

**Limits.** Authors: no coverage, the user must inspect distributions (§6.6). Mine: case
studies only; evidence is anecdotal; the ICFP text was read from the preprint.

**Takeaways for Everygraph.**
1. *Measure the distribution.* Our strategies (`crates/everygraph-oracle/src/strategies.rs`)
   draw a family (16 leaves, union recursion) and decorations; kept loops come at 15%
   (`arb_spec`), isolates and loops at 0-4. Nothing reports what was tested. Add a
   `classify`-style tally to the proptest harness (n, m, loops kept, components, max degree,
   weight kind, chunk-boundary hits) and fail CI if a class we rely on falls below a floor
   (e.g. < 5% kept loops, < 5% graphs crossing a chunk boundary). Where: oracle strategies
   and `tests/properties.rs`. Cost: ~60 lines. Test: print the tally once; I expect few
   graphs that cross the HubNearChunk boundary when n is drawn up to 60.
2. *Generators, not preconditions.* m3-16 relations with preconditions (R2 PageRank "no
   dangling nodes", R11 "c on the returned path") must use generators that satisfy them, not
   `prop_assume!`, or most cases become trivial (the 49%/95% effect).
3. *Size schedule.* proptest grows sizes too, but our `max_n` is fixed per call site; draw
   small first and large later in the nightly run (QuickCheck's schedule) rather than one cap.
4. *Bugs in specs count.* Expect a third of m3-16 failures to be wrong relations (e.g. PageRank
   R2 under dangling nodes). Budget review time for that; do not treat each failure as a
   kernel bug.

**Safe claims and do-not-claim.** Safe: "QuickCheck introduced type-driven generators, a
global size bound and distribution monitoring; its authors warn of a false sense of security
when preconditions skew inputs". Do not cite it for shrinking (later work) or for any
effectiveness number.

**Citation leads.** Hughes, "Experiences with QuickCheck" (2016); Claessen et al. 2010
("SmallCheck and Lazy SmallCheck", exhaustive small inputs); Hypothesis
(maciver-2020-hypothesis); Etna (Shi, Keles et al., JFP, arXiv 2603.27002) for measuring
generators.

**Decision proposed.** adopt the distribution tally and the generator-over-precondition rule.

## collange-2015-exblas

```yaml
title: Numerical reproducibility for the parallel reduction on multi- and many-core architectures
authors: Sylvain Collange, David Defour, Stef Graillat, Roman Iakymchuk
year: 2015
venue: Parallel Computing 49, 83–97
doi: 10.1016/j.parco.2015.09.001
record: openalex:W1953299766 (green OA at HAL hal-00949355v4 and lirmm-01206348)
fulltext: owner download, 2026-11-30 (HAL lirmm-01206348v1, authors' version)
local: /home/tux/graphlab/papers/r7-trust/2015-collange-exblas.pdf sha256:827da6f1c9351d12fe1f8be531adc1c8e7f731a7cb3236d5c89bca141635d795
code: https://github.com/riakymch/exblas @ 856130ebcfe906f519a623d57d1359e744e29042 (licence field "Other"; header "Copyright (c) 2016 Inria and University Pierre and Marie Curie, All rights reserved")
read: full
read_parts: [paper §1–6, Algs. 1–4, Tables 1–2, Figs. 1–6 (references skimmed); code: src/cpu/blas1/superaccumulator.hpp, src/cpu/blas1/ExSUM.FPE.hpp, README.md]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [neal-2015-superaccumulators]
```

**Problem and contract.** Correctly rounded, hence reproducible, sums of large binary64
vectors on CPUs, Xeon Phi and GPUs, at a cost close to the ordinary parallel sum.

**How it works.** Five levels (§ 3, Alg. 2): (1) per-thread or per-lane floating-point
expansions of p terms updated by TwoSum, with an optional early exit; a residue that does
not fit goes to (2) a private superaccumulator: 64-bit signed digits of w = 56 bits with
M = 8 carry-save bits, so carries propagate at most once every 2^7 adds (§ 3.2); (3–4) the
superaccumulators are merged by an ordinary reduction (8 carry bits allow 256 merges
without normalisation) and by MPI; (5) one final rounding with a sticky bit and Add3.
Memory: less than 1 KB per thread on CPUs (§ 4.3). A cost model gives the "staircase"
in dynamic range (§ 3.4).

**Results, with their conditions** (Haswell i7-4770, 2×8-core Sandy Bridge nodes, Xeon
Phi 5110P, K20c, HD 7970; Figs. 4–6).
- Large sums are memory-bound: the plain sum and FPE + superaccumulator both reach about
  23.3 GB/s of the 25.6 GB/s peak on Haswell; one load leaves room for about 68 flops
  (§ 4.3).
- In cache, the non-reproducible parallel sum is 2× (NVIDIA GPU) to 5× (Haswell) faster.
- Worst case, log-uniform inputs over a wide range: 3× (AMD GPU) to 44× (Xeon Phi) slower
  than the non-deterministic sum, still 64 % of Demmel–Nguyen's two-pass method. FPE8 with
  early exit saturates bandwidth up to dynamic ranges of 10^15–10^90 depending on the
  platform.
- TBB's deterministic reduction is about two orders of magnitude slower (75 Macc/s on
  Haswell); MPFR one more order.
- 64 Sandy Bridge processors, 16 M doubles each (out of cache): 7.8 % (FPE8EE) and 9.2 %
  (FPE2) above the plain sum; ReproBLAS 20.6 %; bitrep 2.9–3.1 % but not correctly
  rounded; Demmel fast 95.5 %.

**Limits.** Sums only (dot products in later ExBLAS work); 2015 hardware; the in-cache and
worst-case slowdowns are large. Code licence unclear: read only.

**Takeaways for Everygraph.**
1. **Confirmed by the full read, with the paper's numbers:** an exact sum is close to free
   when the sum is memory-bound and expensive when it is not (2–5× in cache, up to 44× on
   adversarial ranges). This is the ADR 0014 split: long global sums exact (`ExactSum`),
   short per-node sums in a fixed order. The earlier "< 8 %" figure from a secondary
   source now has its primary: 7.8 % for 16 M doubles per processor.
2. Unchanged: an FPE front matters only if a profile shows `ExactSum::add` hot. The
   in-cache gap (2–5×) is the case to watch: a global sum over a small graph or a
   per-block accumulator that sits in cache. That is the fixed-cost issue already in the
   synthesis (one accumulator per reduction block cost 4 % on orkut).
3. Design detail worth copying if `ExactSum` is ever reworked: carry-save bits per digit
   let partial accumulators merge many times with no carry pass (§ 3.2).

**Safe claims and do-not-claim.** Safe: "correctly rounded parallel sums cost 7.8–9.2 %
over a plain parallel sum on out-of-cache data across 64 processors, and 2–5× in cache
(Collange et al. 2015, Figs. 4–6)". Do not quote one overhead figure without saying in or
out of cache, and the dynamic range.

**Citation leads.** Demmel and Nguyen fast reproducible sum (two passes); ReproBLAS;
bitrep (Arteaga et al.); Iakymchuk et al. reproducible CG; Wiesenberger et al. 2019.

**Decision proposed.** adopt as background; nothing to build.

## costa-2026-changepoint

```yaml
title: Evaluating Change Point Detection Methods for Software Performance Regression Analysis
authors: Diego Elias Costa, Michele Tucci, Luca Traini, Daniele Di Pompeo, Thomas Bach, Francois Farquet, David Daly, Simon Eismann, Petr Tůma, Vittorio Cortellessa, André van Hoorn
year: 2026
venue: arXiv preprint (manuscript submitted to ACM TOSEM)
arxiv: 2610.09023
record: arxiv:2610.09023
fulltext: https://arxiv.org/pdf/2610.09023 (v1, 6 Oct 2026)
local: /home/tux/graphlab/papers/r7-trust/2026-costa-changepoint.pdf sha256:bcd7d2530cd9f9adb78e501185f9dff0df1e75b17c10e4ffb0ad79e58261c605
code: https://doi.org/10.5281/zenodo.18889836 (data and scripts; not read)
read: partial
read_parts: [abstract, §1–5 (motivation, related work, study design, datasets, curation), §8 (CPD methods, metrics, RQ3 findings 1–6), §9 (discussion and implications), §10 (threats), §11; §6–7 (characterization, annotation process) skimmed; Tables 4–5 read through the text only]
retrieved: 2026-11-30
area: r7-trust
cites: [daly-2020-changepoint]
cited_by: []
```

**Why this work.** Found by the citation graph (r7-trust-seeds-measurement, a citer of
daly-2020-changepoint). It is the first broad test of the change-point methods that
synthesis § 5.1 proposes for the weekly series (m3-12).

**Problem and contract.** Which change point detection (CPD) methods find the changes that
performance engineers would flag in version-ordered series of benchmark results.

**How it works.** Three industrial datasets (GraalVM, MongoDB, SAP HANA); time and
throughput series only; series shorter than 50 points removed ("methods have been reported
to underperform in time series with fewer than 30 data points", §5.4). 14 experts labelled
1,500 series (up to 5 annotators each). 12 CPD methods (BINSEG, PELT, AMOC, BOCPD,
SEGNEIGH, KCPA, WBS, the MongoDB E-Divisive variant "MONGO", others) scored by F1 with a
±5-point margin, at default parameters and at an "Oracle" grid search per series (an upper
bound, not a practical tuning).

**Results, with their conditions.** (§8, RQ3)
- Default parameters: mean F1 0.84 on GraalVM (mostly stationary, one change point), 0.67
  on MongoDB and 0.65 on SAP; recall about 80%, precision much lower on the last two.
- Tuning raises mean F1 from 0.70 to 0.90, mostly through precision (72% → 92%).
- BINSEG is best overall at default parameters: 94% precision, 83% recall. MONGO
  (E-Divisive) reaches F1 0.86 at default and 0.91 tuned; its production use at MongoDB is
  "intentionally biased toward false positives".
- Series length is the strongest predictor of CPD accuracy (permutation importance 0.50);
  many methods report spurious change points early in a series.
- About one third of the series were hard or impossible for the experts to label; the
  authors place CPD "as tools for prioritization rather than full automation" (§9).

**Limits.** Ground truth is expert judgment, not confirmed regressions; three CI datasets;
time metrics only; the Oracle numbers are upper bounds. Not yet peer reviewed.

**Takeaways for Everygraph.**
1. Change-point detection for m3-12's weekly series needs a series of about 50 points
   before its output means much (their inclusion rule; < 30 is known to fail). At one
   point a week that is about a year. Until then, the paired in-run gate of § 5.1 is the
   only sound gate; the weekly series is a plot, not an alarm.
2. When the series is long enough, start with binary segmentation (BINSEG) at default
   parameters, and treat its output as a list to review, never as a failing check.
3. Cheapest test: none now (no series yet); when 50 weekly points exist, run BINSEG and
   E-Divisive on them and count flags against known code changes.

**Safe claims and do-not-claim.** Safe: "on three industrial datasets, binary segmentation
at default parameters reached 94% precision and 83% recall against expert labels (Costa et
al. 2026, preprint)". Do not claim that CPD finds real regressions with that accuracy (the
labels are expert judgments), or that it works on short series.

**Citation leads.** van den Burg and Williams (CPD benchmark, labelling tool); Fleming et
al. (modified E-Divisive); Reichelt and Kühne (t-test vs others for change detection);
Mühlbauer et al. (CUSUM for performance evolution).

**Decision proposed.** adopt for m3-12: weekly CPD only after about 50 points, BINSEG
first, as a review list.

## curtsinger-2013-stabilizer

```yaml
title: "STABILIZER: statistically sound performance evaluation"
authors: Charlie Curtsinger, Emery D. Berger
year: 2013
venue: ASPLOS '13, pp. 219-228
doi: 10.1145/2451116.2451141
record: crossref:10.1145/2451116.2451141 (s2:1144370d5899f9826c37db7dc1a63711262f6be1)
fulltext: https://people.cs.umass.edu/~emery/pubs/stabilizer-asplos13.pdf (per sota-measurement.md row 8)
local: /home/tux/graphlab/papers/measurement/2013-curtsinger-stabilizer.pdf sha256:819c930cc8f51a65a24cdc46452a29ec2c872391724974d21589a8729dac9c49
read: partial
read_parts: [abstract, §1, §2 (why re-randomization gives normal times), §3 design (code/stack/heap, 500 ms re-randomization), §5 evaluation (Fig. 5 Q-Q, Fig. 6 overhead), §6 (Fig. 7, ANOVA), §7 Table 2]
retrieved: 2026-11-30
area: r7-trust
cites: [mytkowicz-2009-wrongdata, georges-2007-rigorous]
cited_by: [kalibera-2013-rigorous]
```

**Problem and contract.** Remove layout bias by randomizing code, stack and heap layout,
and re-randomizing during the run, so that one run averages many layouts and run times
become close to normal (CLT); then use t-tests / ANOVA.

**How it works.** LLVM pass plus runtime (C, C++ via dragonegg, Fortran; LLVM 3.1):
functions relocated to random addresses; random stack padding per frame; a shuffling
layer over a size-class heap; every 500 ms (default) traps are placed at function entries
and functions are moved on next call (§ 3, Fig. 3).

**Results, with their conditions.** SPEC CPU2006, 18 C/Fortran benchmarks.
- § 1: "simply changing the link order of object files can cause performance to decrease
  by as much as 57%" - stated without a figure or table in what I read.
- Fig. 5: with re-randomization, times are normal for all but three benchmarks (hmmer,
  wrf, zeusmp fail Shapiro-Wilk at 0.05) (§ 6).
- Fig. 6: "a median overhead of 6.7%, and below 40% for all benchmarks", relative to runs
  with randomized link order.
- § 6, Fig. 7 with ANOVA over 18 benchmarks: -O2 over -O1 p = 0.0898 (significant at 90%,
  not 95%); -O3 over -O2 F = 1.335, p = 0.264 - not significant.

**Limits.** LLVM 3.1 only; C++ exceptions unsupported; single-threaded programs; overhead
up to 40% changes what is measured (TLB pressure from a sparse address space); the tool
is not maintained for current toolchains (not checked here).

**Takeaways for Everygraph.**
1. Not usable for Rust today as is; do not port it. The idea that transfers: randomize the
   cheap layout factors per repetition (environment padding, ASLR left on, link or section
   order per build) so layout becomes variance in our CIs.
2. Correction to sota-measurement.md § 6: the 6.7% is a median overhead (Fig. 6), not an
   average.
3. The ANOVA result is a reminder for D-claims: an effect inside the layout noise cannot be
   called real from one build.

**Safe claims and do-not-claim.** Safe: "with layout re-randomization, -O3 over -O2 was
not significant on SPEC CPU2006 (p = 0.264, Curtsinger-Berger 2013 § 6)". Do not cite the
57% link-order figure as a measured result of this paper without its source data.

**Citation leads.** DieHard (Berger-Zorn 2006, shuffled heap); Bhatkar et al. (address
obfuscation); Coz (Curtsinger-Berger, SOSP 2015, causal profiling); lld section shuffling
options (check the current linker manual).

**Decision proposed.** reject the tool; adopt the cheap per-repetition randomization idea
(see mytkowicz-2009-wrongdata).

## daly-2020-changepoint

```yaml
title: The use of change point detection to identify software performance regressions in a continuous integration system
authors: David Daly, William Brown, Henrik Ingo, Jim O'Leary, David Bradford
year: 2020
venue: ICPE '20, pp. 67-75
doi: 10.1145/3358960.3375791
record: crossref:10.1145/3358960.3375791 (arxiv:2003.00584, s2:79503c47b956bd7faf774febade46be648e62a1a)
fulltext: https://arxiv.org/abs/2003.00584 (v1; arXiv title "Change Point Detection in Software Performance Testing")
local: /home/tux/graphlab/papers/r7-trust/2020-daly-changepoint.pdf sha256:bd996e0049a8c731ef4612028790912fccd17a5fa9d1457a2744637e05819e73
code: https://github.com/mongodb/signal-processing-algorithms (named in the paper; not read)
read: full
read_parts: [§1-8; Fig. 1-9 described in text]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Problem and contract.** MongoDB's CI runs thousands of benchmarks every 2 or 24 hours on
cloud test beds (EC2, per ref [13]; not detailed in this paper). Goal: find the commit that changed performance, with few false
alarms. Run-to-run noise: worst case < 10% for most tests, 20% or more for some (§ 1).

**How it works.** The old system (§ 1.1) compared each result with the previous run, a run
a week ago and the last stable release; alert if the change exceeded X% (10% default;
later tuned per test). The new one (§ 2-3) runs E-Divisive means (Matteson-James) on each
test's history (up to ~500 points): hierarchical bisection into clusters with a permutation
test for significance; change points are grouped by commit and triaged by a human
("Build Baron"), who first checks canary workloads that measure only the test system.
Recomputing all series takes < 10 s.

**Results, with their conditions.**
- POC (§ 5.1, 5 months): the old system gave 2,393 first-level tickets, 160 second-level,
  24 "useful" - about 100 alerts per useful one. Change points found all tracked
  regressions; of 10 sampled unmatched change points, 2 were real, 4 noise, 4 unclear
  ("false positive rate between 40% and 80%").
- Production (§ 5.2, 3 months of 2019): 12,321 change points on 178 commits; 126 of 178
  have a Jira ticket; "from 100 notifications leading to 1 tracked issue, to 9
  notifications leading to 6 worth follow-up and 4 tracked issues".

**Limits.** No ground truth; counts depend on triage practice; E-Divisive needs several
points after a change, so it "cannot tell you anything about the most recent test run"
and misses a change reverted soon after (§ 6, Fig. 9). Industrial experience report.

**Takeaways for Everygraph.**
1. Our m3-12 gate compares a PR with a baseline run, a static rule like MongoDB's old
   system (per-case delta is their "adjust the thresholds separately" band-aid). Their data
   says such systems drown in alerts. For the weekly tracked series (m3-12 "weekly run"),
   add change-point detection over history; keep a PR-time A/B (interleaved, both
   binaries in one run) for the merge decision.
2. Canary cases: one or two fixed, code-independent workloads (e.g. a memory-bandwidth
   pass and a sequential-read of a fixed file) in every official run; a significant change
   in a canary marks the run, not the code. Cheap: one spec case each.
3. Licence and code not checked; the algorithm is published (Matteson-James 2014) and a
   few hundred lines; no dependency needed.

**Safe claims and do-not-claim.** Safe: "a threshold-based CI alerting system produced
about 100 alerts per useful one at MongoDB (Daly et al. 2020, § 5.1)". Do not quote the
40-80% as a measured false-positive rate; it is from 10 sampled points.

**Citation leads.** Matteson-James 2014 (E-Divisive, JASA 109(505), doi 10.1080/01621459.2013.849605); Ingo-Daly 2019 (reducing
variability in performance tests on EC2, a blog post - ref [13], the canary reference); later MongoDB
change-point papers (not checked); Google's "window deviation analyzer" (§ 7).

**Decision proposed.** adopt canary cases; experiment with change-point detection on the
weekly series; keep interleaved A/B for PR gating.

## dauner-2026-sampling

```yaml
title: Evaluating the Influence of Measurement Frequency on Energy Readings Using Intel RAPL and NVIDIA NVML
authors: Maximilian Dauner, Manuel Steinberg, Andreas Brunnert, Benedikt Schicker, Benedikt Zönnchen
year: 2026
venue: HotCarbon 2026; ACM SIGENERGY Energy Informatics Review 6(2), July 2026 (page footer)
doi: none found (Crossref title query returned no match on 2026-11-30)
record: s2:13f556733c4c9e32afcc6299e890d0b0b2c7620a (title and first author only)
fulltext: https://hotcarbon.org/assets/2026/paper-46.pdf
local: /home/tux/graphlab/papers/r7-trust/2026-dauner-rapl-sampling.pdf sha256:c3afd5f25f17b7d9e92b681c390a197b26f39a5d2753aebad267735a87e3fb9a
read: partial
read_parts: [abstract, §1–§6 text, Figs. 1–2 (set-ups), captions of Figs. 3–4; the plotted values of Figs. 3–4 were not read]
retrieved: 2026-11-30
area: r7-trust
cites: [raffin-2024-rapl-software, khan-2018-rapl]
cited_by: []
```

**Why this card.** It is the closest peer-reviewed work found (2022–2026) that reads RAPL on a
recent AMD desktop CPU (Ryzen 9 5950X, Zen 3) next to an external wall meter. It is NOT an
accuracy study of AMD RAPL. No such study for Zen 3 or Zen 4 was found (see Citation leads).

**Problem and contract.** How the sampling interval (0.5 ms to 1 s) changes energy read from
RAPL (CPU) and NVML (GPU). The external meter is a "system-level reference", not a CPU ground
truth (§3).

**How it works.** Two platforms: dual Xeon Gold 6326 server with PDU meters; desktop Ryzen 9
5950X with a Shelly plug meter between socket and PSU (§3, Fig. 2). NAS Parallel Benchmarks
EP, CG, LU (C++ port). RAPL read through powercap, wrap-around corrected. 14 intervals × 3
repetitions; 10 s ramp-up and ramp-down; 3 min idle between runs (§3). Each interval is
compared with the 1 s interval of the same platform and benchmark.

**Results, with their conditions.**
- RAPL aggregate energy is stable at intervals ≥ 10 ms: mean absolute deviation from the
  1 s baseline 0.57 % (full window), 0.69 % (workload window) (§4). The deviation pools
  both CPUs; a per-platform value is not in the text.
- At 0.5 ms about half the RAPL reads are stale, energy shifts by 6.1 % on average and
  runtime overhead is 2.4 %; at 1 ms 4.6 % stale, 0.9 % overhead; at 10 ms 3.7 %, 0.4 % (§4).
- RAPL power relative to wall power is "stable across intervals" (§4, Fig. 4). The ratio
  for the Ryzen is only in the figure; I did not read its value.

**Limits.** Three repetitions per cell. No calibration of the Shelly meter is reported.
The paper says it reads "package-plus-DRAM" on both CPUs; AMD Zen exposes no DRAM domain
(raffin-2024-rapl-software), so on the Ryzen this is package only — the paper does not
say so. Stability across sampling intervals is precision, not accuracy: a model with a
constant bias would pass the same test. Zen 3, not Zen 4.

**Takeaways for Everygraph.**
1. m9-17: read package energy at start and end of each repetition (plus wrap-around
   handling), or sample at ≥ 10 ms. Do not sample at ≤ 1 ms. Cost: tiny. Test: A/A pairs
   on one kernel; the energy ratio CI should sit within about ±1 %.
2. The run-to-run repeatability of about 0.6 % suggests RAPL is precise enough to rank two
   variants of our code on one machine. It says nothing about bias between variants
   (schone-2021-zen2: memory energy not fully captured on Zen 2).
3. A Shelly-class plug meter is the cheap external check this paper used. It needs the
   owner's hands.

**Safe claims and do-not-claim.** Safe: "on a Zen 3 desktop, RAPL package energy sampled at
10 ms or coarser repeated within about 0.6 % across sampling intervals (Dauner et al. 2026)."
Do not claim: "AMD RAPL is accurate" or any error bound against true CPU energy.

**Citation leads.** Searched for Zen 3/Zen 4 RAPL accuracy (web search, Semantic Scholar
429, arXiv API 429, dblp anti-bot page): none found. A 2026 arXiv paper (2604.07345,
generative-AI power profiles, EPYC Genoa) says no AMD validation sources were found —
seen in a search snippet only, not read. arXiv 2611.22160 (Genoa RAPL plus BMC/IPMI
dataset) might allow a comparison — not read. Jay et al. CCGrid 2023 (software power meters):
Intel Broadwell only, checked.

**Decision proposed.** adopt the sampling rule (≥ 10 ms or start/end reads); monitor for a
real Zen 4 accuracy study.

## demmel-2015-reproducible

```yaml
title: Parallel Reproducible Summation
authors: James Demmel, Hong Diep Nguyen
year: 2015
venue: IEEE Transactions on Computers 64(7), 2060–2070
doi: 10.1109/TC.2014.2345391
record: openalex:W2069000895
fulltext: local copy (earlier review; author PDF)
local: /home/tux/graphlab/papers/numerics/2015-demmel-parallel-reproducible-sum.pdf sha256:dd272dd5d62d0acabdc3c1ea7b2c1ce6ce87c17aeee962c67de9bfd4f9ec2e91
read: full
read_parts: [§1–6, Alg. 1–7, Table 1, Fig. 4–5]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [ahrens-2020-binned, arteaga-2014-bitrep, muller-2018-aggregation]
```

**Problem and contract.** A sum of binary64 values that is bit-identical for any order,
any assignment to processors, any reduction tree, any platform with IEEE 754 to-nearest
arithmetic. Not exact: the error bound is n·2^-28·ε·max|v_i| (K = 3, W = 40), about
2^-28 times the bound of ordinary summation. One reduction, 6 doubles per accumulator.

**How it works.** Pre-rounding (§3): add each v to a large constant M (Rump's extraction,
Alg. 1); the leading part q = (M ⊕ v) ⊖ M is a multiple of ulp(M), so all leading parts
add without error, in any order. Setting the last bit of v (Alg. 4, "OR-bit") removes the
tie case, so plain to-nearest works. 1-Reduction (§4, Alg. 6): exponent range cut into
fixed bins of W = 40 bits; keep the K leftmost non-empty bins; each bin is a pair (S_k
running sum, C_k carry count); renormalize carries every NB ≤ 2^11 adds. Merge (Alg. 7)
aligns two K-bin windows by their top bin and adds pairwise. Max n ≈ 2^62 (§4.2).

**Results, with their conditions.**
- Cost per element (Fig. 4, one Sandy Bridge core at 2 GHz, warm cache, n = 10^2..10^7):
  Alg. 5 with K = 3 runs at an effective ≈ 7 FAdds/element, ≈ 8 out of L3; MKL `dasum`
  ≈ 1 in cache, rising to ≈ 3 for n > 2·10^6 (memory bound). Values read off a figure.
- Theoretical: 7n FAdd + 3n FOr for K = 3 (§5.2); the OR runs in parallel with the add
  on Sandy Bridge.
- Scaling (Fig. 5, Cray XC30 "Edison", 10^6 doubles split over p = 1..1,024 processes):
  ≥ 3× slower than `dasum`+MPI_Reduce at small p; 20% slower at p = 1,024, where
  communication dominates. Two-reduction variants are about 2× slower than 1-Reduction
  at large p.
- Accuracy (Table 1): sin(2πi/n) sum: ordinary sums anywhere in [−1, 1], reproducible
  sum 1.5e-15.
Not shown: shared-memory threads, scatter/group-by, any graph workload.

**Limits.** Not exact: with large exponent range and huge cancellation the result can
keep only a few correct bits (§4.3). The authors call the 7× flop count a slowdown that
"cannot be amortized easily" in compute-bound code (§6). Overflow/underflow handling is
deferred to the ARITH'13 paper; fixed in Ahrens et al. 2020.

**Takeaways for Everygraph.**
1. Binned summation gives reproducibility at 48 B and ~7 FAdds per add; our `ExactSum`
   gives exactness at 544 B and a few integer ops per add. For global scalars (one
   accumulator per worker) memory does not matter and our cost is in the same range, so
   switching buys nothing. Keep `ExactSum` (ADR 0014, R6).
2. Their scaling result says the per-element cost hides behind memory traffic only when
   the sum is memory bound. A global scalar inside a PageRank sweep is not memory bound
   by itself: its adds compete with the pull. Measure the share of `ExactSum::add` in a
   PageRank iteration (perf, orkut, 16 threads) before any redesign.
3. Their "deterministic order" non-solution (§3) is our per-node rule: fixed order is
   enough where the data fixes the order. Binned or exact accumulators are needed only
   where the schedule does.

**Safe claims and do-not-claim.** Safe: "binned reproducible summation needs one
reduction of 6 doubles and about 7 flops per element (Demmel and Nguyen 2015)". Do not
claim it is exact or correctly rounded; do not quote the 20% figure for shared memory.

**Citation leads.** Demmel and Nguyen ARITH 2013 (Fast reproducible FP summation; URL
dead per earlier review); Rump 2009 SISC "Ultimately fast accurate summation"; Villa et
al. CUG 2009 (non-associativity on Cray XMT); Taufer et al. IPDPS 2010.

**Decision proposed.** reject as a replacement for `ExactSum`; keep as the reference for
"reproducible but not exact" if a per-entity float accumulator is ever needed.

## dietz-2012-overflow

```yaml
title: Understanding Integer Overflow in C/C++
authors: Will Dietz, Peng Li, John Regehr, Vikram Adve
year: 2012
venue: ICSE 2012 (34th International Conference on Software Engineering), 760–770; extended in ACM TOSEM 25(1), 2015, doi 10.1145/2743019
doi: 10.1109/ICSE.2012.6227142
record: crossref:10.1109/ICSE.2012.6227142
fulltext: https://www.cs.utah.edu/~regehr/papers/overflow12.pdf (author copy)
local: /home/tux/graphlab/papers/r7-trust/2012-dietz-integer-overflow.pdf sha256:1938bb339678875ad55dd17a3c8a8d20e8db094c9d91f7d18d821fb8460d91cc
read: full
read_parts: [abstract, §I–III (IOC, Table I, Table II taxonomy, overhead §III-D), §IV-A–E (Table III, time bombs, Table IV, wild bugs), §VI conclusion]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Problem and contract.** How common are integer overflows in real C/C++ code, which are
intended, and which are bugs? Dynamic checking (IOC, a Clang front-end pass) of signed and
unsigned overflow, shifts, division, lossy conversions.

**How it works.** IOC inserts precondition or CPU-flag checks at the AST level and logs
operator, types and values (§III). Taxonomy (Table II): intentional vs unintentional ×
undefined vs defined. Type 3 (unintentional, undefined) and Type 4 (unintentional,
defined — e.g. unsigned wraparound) are implementation errors; Type 1/3 can be "time
bombs" that a later optimizer exploits.

**Results, with their conditions.** SPEC CINT2000 "ref" inputs (§IV-C, Table III): 219
static overflow sites in 8 of 12 benchmarks; 148 unsigned, 71 signed; most common uses:
hashing 128, overflow checks needing -fwrapv 37, bit manipulation 25, RNG 6; "the vast
majority … were not bugs" — overflow by itself is not a good bug indicator. 254.gap loops
forever unless -fwrapv (§IV-C9). Time bombs: SafeInt's −INT_MIN broken by a newer G++;
CERT IntegerLib's own overflow check overflows (§IV-E2). Undefined overflows reported in
SQLite (13), PHP (30), Firefox (18), GCC (71), PostgreSQL (29), Python (28), and others;
only Kerberos, libpng and libjpeg were clean. Overhead: precondition checks −0.5% to
191%, mean 44% (§III-D).

**Limits.** C/C++ semantics; dynamic, so only executed paths; SPEC is not a parser corpus.

**Takeaways for Everygraph.** In Rust signed overflow is not undefined, but release
builds **wrap silently** unless `overflow-checks` is on. Our `[profile.release]`
(Cargo.toml l. 101–106) does not set it; dev, test and cargo-fuzz builds have it
(cargo-fuzz 0.13.2 adds `-Cdebug-assertions` unless `-O`; `tools/fuzz.sh` does not pass
`-O`). So fuzzing finds overflow as a panic, but the shipped binary turns the same input
into a wrapped size — a Type 4 error that then indexes or allocates wrongly. Clippy's
`cast_possible_truncation`/`cast_possible_wrap`/`cast_sign_loss` are on (Cargo.toml
l. 55–58) but `arithmetic_side_effects` is not.
Rule R-arith (readers): all arithmetic on values from the input uses `checked_*` (or
`u128`) and returns a typed error; never plain `+`/`*`. Cheapest proofs: (a) build the
fuzz replay once in release **without** overflow checks and compare outcomes with the
checked build (any difference = silent wrap reachable); (b) or set `overflow-checks =
true` for the reader crates in release and measure cost on the ingest benchmark (Dietz's
44% mean is for C everywhere, not for header parsing — expect far less). arrow-rs #11516
(RLE run length `* 8` unchecked; panics in debug, wraps in release) and #12099 (varint
of > 10 bytes wraps via `wrapping_shl`) are this class in the Parquet crate (2026).

**Safe claims and do-not-claim.** Safe: "intentional wraparound is common, so overflow
detection needs explicit intent (Dietz et al., 219 sites in SPEC CINT2000)". Do not
transfer C undefined-behaviour time bombs to safe Rust; the Rust risk is silent wrap.

**Citation leads.** TOSEM 2015 extended version; Brumley et al. RICH (NDSS 2007);
Wang et al. KINT (OSDI 2012); Rust RFC 560 (integer overflow); clippy
`arithmetic_side_effects`.

**Decision proposed.** adopt R-arith; experiment (a) this milestone; decide (b) from
its result.

## ding-2021-ossfuzz

```yaml
title: An Empirical Study of OSS-Fuzz Bugs
authors: Zhen Yu Ding, Claire Le Goues
year: 2021
venue: MSR 2021
doi: 10.1109/MSR52588.2021.00026
arxiv: 2103.11518
record: arxiv:2103.11518
fulltext: https://arxiv.org/pdf/2103.11518
local: /home/tux/graphlab/papers/r7-trust/2021-ding-ossfuzz-bugs.pdf sha256:47af1e9401ec6263121adc678bf52f3e016de3076526e4b1906846cb8833d0b6
read: partial
read_parts: [abstract, §I–III (data), RQ on fault types (Fig. 3), flakiness, time-to-detect (Fig. 5), time-to-fix]
retrieved: 2026-11-30
area: r7-trust
cites: [klees-2018-fuzzing]
cited_by: []
```

**Problem and contract.** What does continuous fuzzing find in practice, how fast, and
what goes wrong? 23,907 OSS-Fuzz bug reports from 316 projects, May 2016 onward.

**How it works.** Mining ClusterFuzz/Monorail reports: fault type, flakiness
("unreliable reproduction"), regression range, time to detect and to fix.

**Results, with their conditions.** Six fault types — timeout, out of memory, null
dereference, stack overflow, memory leak, abort — make 52% (12,316/23,907) of bugs (Fig. 3).
13% of bugs are flaky; timeouts are 30% flaky (1,225/4,054) and OOMs 20% flaky, far above
other types. Median time to detect a regression is 5 days; flaky bugs 34 vs 4 days;
timeouts a median of 32 days to detect. Campaigns show "punctuated equilibria": long quiet
periods, then spikes after fuzzer or harness changes. Few CVEs are filed.

**Limits.** OSS-Fuzz runs with Google's compute (many cores, continuously); C/C++ heavy;
fault types as ClusterFuzz labels them.

**Takeaways for Everygraph.**
1. Our fuzzing is 5 minutes per target on pull requests and one hour per target nightly
   (`fuzz.yml`), a small fraction of OSS-Fuzz's budget, so a regression in a decoder may
   take many nights to surface; the PR replay of the corpus is what gives a fast signal.
   Consider applying to OSS-Fuzz (free for open-source projects with users; needs the
   owner's account and a maintainer contact) once 0.1 ships. Cost: integration files;
   risk: public bug reports after 90 days.
2. Timeouts and OOMs are the flakiest findings. Our memory search uses deterministic byte
   counts (memtest), not RSS or wall time — **level**; keep it so. For time, use a
   deterministic work counter (operations or bytes decoded) as the hang oracle in fuzz
   targets, not a wall-clock timeout.
3. A harness change (new target, new dictionary) is when spikes come: budget triage time
   after each such change.

**Safe claims and do-not-claim.** Safe: "in OSS-Fuzz, timeouts and OOMs are the flakiest
fuzzer findings, and regressions were detected in a median of 5 days." Do not transfer the
5-day figure to our much smaller budget.

**Citation leads.** Klees et al. CCS 2018; Klooster et al. (CI fuzzing); "fuzz blockers";
OSS-Fuzz Rust integration docs; Ding & Le Goues follow-ups on flaky fuzzer bugs.

**Decision proposed.** adopt (2) now; defer (1) to after the first release.

## dolan-2002-profiles

```yaml
title: Benchmarking Optimization Software with Performance Profiles
authors: Elizabeth D. Dolan, Jorge J. Moré
year: 2002
venue: Mathematical Programming 91(2)
doi: 10.1007/s101070100263
arxiv: cs/0102001
record: crossref:10.1007/s101070100263
fulltext: https://arxiv.org/pdf/cs/0102001 (v2, 2004)
local: /home/tux/graphlab/papers/r7-trust/2002-dolan-performance-profiles.pdf sha256:e142fd143bb235aa067eb2a56f4ade86209f38ccbda221cb9efc23c03a540b1c
read: full
read_parts: [§1–5 (all, short paper)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Problem and contract.** Summarizing many solvers on many problems: averages are dominated
by the hardest problems and must drop problems where any solver failed; rankings hide by
how much a solver loses.

**How it works.** For problem p and solver s, the ratio r(p,s) = t(p,s) / min over solvers
of t(p,·); a failure gets r = r_M, larger than any real ratio. The profile
ρ_s(τ) = |{p : r(p,s) ≤ τ}| / |P| is the fraction of problems on which s is within a
factor τ of the best. ρ_s(1) is the share of wins; ρ_s just below r_M is the share solved.
The choice of r_M does not change the plot below r_M (§ 2).

**Results, with their conditions.** Worked examples on optimization solvers (COPS problems);
the method, not the solvers, is the contribution.

**Limits.** The profile of one solver depends on which other solvers are in the set
(the best time moves); it needs a set of problems that represents the use. Noise in t is
not modelled.

**Takeaways for Everygraph.**
1. **Failures become data.** Our capacity curve (m3-12 S9) and the public report (m8-03)
   compare tools that OOM, refuse or time out at small budgets. A profile over (graph ×
   kernel × budget) cases counts a failure as r_M instead of dropping the case, which is the
   fair treatment of the "never runs out of memory" promise. Where: `everygraph-bench`
   `report` (a profile table or plot) and the m8-03 protocol (aggregation rule).
2. Use it beside, not instead of, per-case ratios with intervals (m3-18): a profile hides
   which case is lost, and its curves move when a tool is added — state the tool set.
Cost: a few dozen lines in the report; risk: low. Cheapest test: build the profile from
`bench/results/references/` rows (existing) and see whether it changes any conclusion of
the current tables.

**Safe claims and do-not-claim.** Safe: "a performance profile shows the share of cases
each tool solves within a factor τ of the best, with failures counted." Do not read
ρ_s(τ) as a probability for cases outside the benchmark set.

**Citation leads.** Gould & Scott, "A note on performance profiles for benchmarking
software" (ACM TOMS 2016); Moré & Wild data profiles (SIAM J. Optim. 2009); Fleming &
Wallace 1986 (geometric mean).

**Decision proposed.** adopt for m8-03 and the capacity curve, with per-case ratios beside.

## duplyakin-2023-ordering

```yaml
title: Avoiding the ordering trap in systems performance measurement
authors: Dmitry Duplyakin, Nikhil Ramesh, Carina Imburgia, Hamza Fathallah Al Sheikh, Semil Jain, Prikshit Tekta, Aleksander Maricq, Gary Wong, Robert Ricci
year: 2023
venue: USENIX ATC '23
doi: none (USENIX open access)
record: s2:dee0652584849bfa914cd1c009bea949ccec4d5b (DBLP conf/usenix/DuplyakinRISJTM23)
fulltext: https://www.usenix.org/system/files/atc23-duplyakin.pdf
local: /home/tux/graphlab/papers/measurement/2023-duplyakin-ordering-trap.pdf sha256:d6526d8e7c74f1d295b5f5afc805f9153aeb57a1f64ecd8bc22e88e209a7356c
read: partial
read_parts: [abstract, §1, §2 survey (Table 1), §3 method (Alg. 1-2), §4 dataset, §5 analysis (Table 2, Fig. 4-6); §6 OrderSage and §7 case studies skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [abedi-2017-rmit, maricq-2018-variability, mytkowicz-2009-wrongdata]
cited_by: []
```

**Problem and contract.** Does the order of trials inside a run change results enough to
change conclusions? A method to test it, a 9-month data set, and a tool (OrderSage).

**How it works.** Alg. 1: pick a fixed baseline order; define a reset (here: reboot) between
runs; run half of the runs in the fixed order and half in a fresh random permutation,
interleaving the two kinds over time; per test, Kruskal-Wallis between fixed and random
order with Bonferroni correction. Alg. 2: rank-based 95% CIs of the median for each
order. Case 1: CIs do not overlap ("could change conclusions"); case 2: a median lies in
the other's CI; case 3: inconclusive.

**Results, with their conditions.** ~2.3 M trials of 25 benchmarks (STREAM and other
memory and CPU microbenchmarks) on > 1,700 CloudLab servers of 13 hardware types, > 9,000
runs. Configuration = {test, hardware type}.
- Fig. 4: percent difference of means, fixed vs random order: average |delta| 8% (memory),
  7.3% (CPU); "the order can bias performance by 50% or more" for some configurations.
- Fig. 6: case 1 for 81% of memory and 56% of CPU configurations, "72% of all
  configurations".
- Table 1, 56 papers with all three AEC badges from OSDI '21, SOSP '21, EuroSys '22: 36-37
  artifacts (64-66%) use a fixed order; 17 (30%) leave it undefined; none randomise;
  "53-54 artifacts out of 56 (94-96%) used undefined or fixed orderings". Reset procedures
  in 16-27 artifacts (29-48%).

**Limits.** Microbenchmarks; with millions of points, CIs are tiny, so "non-overlapping"
can flag small differences (case 1 means "order changes the median", not that a published
conclusion flips). Random order converts order bias into variance; it does not say which
order is "right".

**Takeaways for Everygraph.**
1. Correction to sota-measurement.md § 2: "94% of artifacts use one fixed order" is wrong;
   64-66% use a fixed order and 94-96% use a fixed or undefined order (Table 1).
2. Our harness: `--interleave` gives random-order rounds; the default is fixed order.
   What is missing is Duplyakin's order-sensitivity test: m3-26 already plans "interleaving
   checked against run order" - use their design: alternate fixed-order and random-order
   runs (not one each), Kruskal-Wallis plus CI overlap per case, recorded in the result file.
3. Their reset is a reboot. Ours is a settle window and a cgroup; we cannot reboot in a
   coordinator window. State that limit in bench/README.md.

**Safe claims and do-not-claim.** Safe: "on 1,700 servers, fixed vs random trial order
gave non-overlapping median CIs for 72% of microbenchmark configurations (Duplyakin et al.
2023, Fig. 6)". Do not say 72% of conclusions were wrong, or that 94% use a fixed order.

**Citation leads.** OrderSage (artifact of the paper); NPBench case study (§ 7); Maricq
2018; Mytkowicz 2009.

**Decision proposed.** adopt: run the order-sensitivity test once per spec family (m3-26)
and make interleaving the default for official comparisons.

## dutra-2023-formatfuzzer

```yaml
title: "FormatFuzzer: Effective Fuzzing of Binary File Formats"
authors: Rafael Dutra, Rahul Gopinath, Andreas Zeller
year: 2023
venue: ACM TOSEM 33(2), pp. 1-29
doi: 10.1145/3628157
record: crossref:10.1145/3628157 (arxiv:2109.11277)
fulltext: https://arxiv.org/abs/2109.11277 (local copy from the earlier review)
local: /home/tux/graphlab/papers/testing/2023-dutra-formatfuzzer.pdf sha256:ba0ec4ed20dc71896d23739f330c536ade8fe13b1c485ba26b19ce6e79164134
read: partial
read_parts: [abstract, §1, §5 (decision seeds), §6 (smart mutations), §7 RQ1-RQ8 takeaways and setup, Table 2-3 captions]
retrieved: 2026-11-30
area: r7-trust
cites: [claessen-2000-quickcheck]
cited_by: []
```

**Problem and contract.** Format-agnostic fuzzers (AFL, libFuzzer) waste most inputs on
invalid binary files. FormatFuzzer compiles a 010 Editor binary template into C++ that is a
parser, a generator and a mutator for the format.

**How it works.** Every generator decision (a length, a chunk type, an optional field) reads
bytes from a *decision seed* (§5). Given a decision seed, generation is deterministic; parsing
a file reconstructs a decision seed that regenerates it (not unique). Mutating the decision
seed - by AFL, or by "smart" operators (abstraction, replacement, insertion, deletion of whole
chunks; §6.2) - yields files that are still valid with high probability. "Evil" decisions
deliberately break constraints (checksums, sizes) to reach error handling.

**Results, with their conditions.** Xeon E5-4650L, 64 cores, 756 GB, Debian 10; 24 h per
fuzzer on one core, 10 runs per experiment (§7).
- Valid files: about 4.9x more than AFL (geometric mean; min 1.2x) (Takeaway 4).
- Smart mutations over decision seeds give higher validity than chunk-copy mutations as in
  AFLSmart (Table 3, Takeaway 5).
- Format-aware and agnostic fuzzing cover different lines; AFL+FormatFuzzer beats black-box
  generation (Takeaways 9-11).
- Bugs: in "initial fuzzing experiments", 16 distinct segfaults (by stack trace) and 8 aborts
  in ffmpeg, at least 8 distinct bugs fixed; others in timidity (RQ8).

**Limits.** Authors: templates must be extended for generation (Table 1 lines of code).
Mine: effectiveness is measured as validity and coverage; bugs come from exploratory runs,
counted by stack trace, with no comparison arm - Klees' ground-truth rule is not met
(klees-2018-fuzzing). No statistical test reported in the parts I read.

**Takeaways for Everygraph.**
1. *Decision seeds = our "odd byte" mode.* The adjacency target already encodes a small CSR
   from the input and then damages it; per the brief, targets now exist for container,
   columns, hierarchy, egmap and text. Make the pattern uniform: every structured target
   reads its *decisions* through one `arbitrary::Unstructured` (lengths, section kinds,
   counts), so libFuzzer's mutations act on decisions, and a separate tail damages bytes
   ("evil" decisions). Where: `crates/everygraph-format/fuzz/fuzz_targets/*`. Cost: small
   per target. Cheapest test: measure the fraction of inputs that pass `open` on the
   container target with and without the decision layer, over one 10-minute run each.
2. *Validity is the cheap metric.* Report the share of fuzz inputs that reach the decoder
   past the header check; if it is < 10%, the target mostly tests the header parser.
3. *Do not adopt the toolchain* (010 templates → C++); Rust's `arbitrary` gives the same idea.
4. Same idea for graphs: maciver-2020-hypothesis's byte-stream generator; one shared
   decision-driven graph generator could serve proptest, fuzzing and shrinking.

**Safe claims and do-not-claim.** Safe: "generating from decision seeds keeps mutated binary
inputs valid far more often than format-agnostic mutation". Do not cite its bug counts as a
comparison with other fuzzers.

**Citation leads.** AFLSmart (Pham et al., TSE 2019; verify); Nautilus/Superion grammar
fuzzers (cited in §7); libFuzzer structure-aware fuzzing docs; `arbitrary` crate docs.

**Decision proposed.** adopt (decision-seed layer in every structured fuzz target; validity
share reported nightly).

## fifield-2019-zipbomb

```yaml
title: A better zip bomb
authors: David Fifield
year: 2019
venue: 13th USENIX Workshop on Offensive Technologies (WOOT 19)
doi: none (USENIX open access; https://www.usenix.org/conference/woot19/presentation/fifield)
record: s2:c1087b6f404403390ca59bded1e52f7cb8de1422 (DBLP conf/woot/Fifield19)
fulltext: https://www.usenix.org/system/files/woot19-paper_fifield.pdf (copy taken by the earlier review)
local: /home/tux/graphlab/papers/testing/2019-fifield-zipbomb.pdf sha256:b8976f7ad5253d67670ce4546cf5df01e13b71abf4cb5bf269f036a0d1432b7c
read: full
read_parts: [abstract, §1–5 (construction, optimization), §7–9 skimmed (Zip64, bzip2, extra-field quoting), §10 discussion, Tables 1–2]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Problem and contract.** Build a zip file whose unzipped size is as large as possible
while staying compatible with common zip parsers. No recursion: one layer of zip. The
attack target is any program that extracts or scans untrusted zip files.

**How it works.** A DEFLATE stream alone cannot exceed a ratio of about 1032 (§1, §5.1).
The trick is in the container, not the codec: many central-directory entries point into
one shared "kernel" of compressed data (full overlap, §3). For compatibility the
quoted-overlap form (§4, Fig. 3) puts a 5-byte non-compressed DEFLATE block before each
local file header, so header N "quotes" header N+1 as data and all files share the kernel
as their tail. Output grows quadratically with the number of files (§5.2: S(N) is a
quadratic in N), until the format's 16- and 32-bit limits (§5.3); Zip64 lifts them (§7).

**Results, with their conditions.** Table 1: 42 kB → 5.5 GB (zbsm.zip, ratio about
128 thousand), 10 MB → 281 TB (zblg.zip, about 28 million), 46 MB → 4.5 PB with Zip64
(zbxl.zip, about 98 million). bzip2 has a single-stream ratio of about 1.4 million but
cannot be quoted, so it helps only for small files (§8, Fig. 6). Table 2: parser
compatibility differs widely; streaming parsers that read front to back do not follow
overlapping entries (§10).

**Limits.** A construction paper; no measurement of victims. The author says (§10) that
refusing overlap stops only this class; other bombs exist; sizes in metadata may not match
real sizes, so summing declared sizes is not a defence; robust protection is a sandbox
limiting time, memory and disk.

**Takeaways for Everygraph.**
1. Rule R-amp (all readers): no two pointers of the same kind may share bytes, and what a
   reader holds is linear in the bytes it read. The `.eg` spec § 7 "No amplification" now
   says this (sections may not overlap; names counted against the TOC length;
   `layout.rs` l. 195–204 checks `names_at + names_len == len` before
   `Vec::with_capacity(n)`). Test that exists: `verify.rs`
   `a_provenance_record_is_read_once_however_many_sections_refer_to_it` (reads < 3 × file).
   Test still missing: the earlier review's Challenge 1a assertion "held after open ≤
   2 × (header + TOC) bytes" under a counting allocator, run on every fuzz-corpus input.
   The fuzz runs only cap a single allocation at 64 MiB (`tools/fuzz.sh` l. 30), which
   for a 64 KiB container input still allows 1024× amplification.
2. The text reader bounds parallel zstd groups by output (`decompress.rs` l. 321–345:
   `16 × compressed + 64 KiB`) and streams the rest. Memory is bounded; **time is not**:
   our own test shows 4 compressed bytes → 100,000 output bytes (`text/tests.rs`
   l. 595–604, 25,000×). Rule: count decoded bytes as work and let a cap or progress
   report cover them; a 1 MiB file of such blocks is about 25 GB of empty lines
   (estimate from that ratio, not run).
3. `.egmap`/PMTiles: shared tile offsets and run-length entries are exactly the overlap
   pattern; the per-tile decoded-size cap of Challenge 10 is the right bound (m5-02).
Licence: paper text only.

**Safe claims and do-not-claim.** Safe: "a single DEFLATE stream is bounded near 1032×;
container-level pointer sharing is what reaches 10^7–10^8× (Fifield 2019, Table 1)". Do
not claim that rejecting overlap makes a reader safe (§10 says it does not).

**Citation leads.** Pellegrino et al., "In the Compression Hornet's Nest", USENIX Security
2015 (compression bombs in network services); Coldwind 2018 "Ten thousand security
pitfalls: the ZIP file format"; Nail (Bangert & Zeldovich, OSDI 2014); RFC 8878 (zstd
block sizes, for our own ratio bound).

**Decision proposed.** adopt (rules 1–2 already in the spec); experiment: the counting-
allocator amplification assertion in the container and egmap fuzz targets.

## ganesan-2017-cords

```yaml
title: "Redundancy Does Not Imply Fault Tolerance: Analysis of Distributed Storage Reactions to Single Errors and Corruptions"
authors: Aishwarya Ganesan, Ramnatthan Alagappan, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau
year: 2017
venue: FAST 2017 (15th USENIX Conference on File and Storage Technologies); extended in ACM TOS 2017
doi: none for FAST (USENIX open access; https://www.usenix.org/conference/fast17/technical-sessions/presentation/ganesan)
record: s2:4bbd9d77460a14a628119d05332360c5d78df8d3
fulltext: USENIX open PDF (copy taken by the earlier review)
local: /home/tux/graphlab/papers/testing/2017-ganesan-cords.pdf sha256:228845e4e684d8cdd65e4277ef5363286b6a0c9d9e20b2ae2bbe765dcecf063a
read: partial
read_parts: [abstract, §1, §2.1 (fault model, Table 1), §3 (errfs), §4.2 observations #1–#5, §4.3 file-system implications]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Problem and contract.** How do replicated storage systems (Redis, ZooKeeper,
Cassandra, Kafka, RethinkDB, MongoDB, LogCabin, CockroachDB) react to **one** file-system
fault on one node: a block corrupted (zeros or junk), a read EIO, a write EIO or ENOSPC?

**How it works.** errfs, a FUSE file system, injects exactly one fault into one block of
one file per run of a workload (errbench); outcomes are classified locally and globally.

**Results, with their conditions.** §2.1 (cited field data): 8.5% of near-line disks
develop latent sector errors; btrfs and ZFS turn corruption into EIO. §4.2: #2 faults are
often undetected or turn into crashes; #3 redundancy is underused — one fault can cause
data loss or unavailability; **#4 crash and corruption handling are entangled**:
RethinkDB, on a metablock checksum mismatch, runs crash recovery and rolls back an
acknowledged transaction; Kafka treats a corrupt log entry as a crash and truncates all
later data; #5 corruption can spread to intact replicas (Cassandra read repair, Redis
resync).

**Limits.** Single faults only; distributed systems, not single files; 2016 versions.

**Takeaways for Everygraph.**
1. #4 is now handled in our spec: a damaged newest TOC falls back **and says so**, and
   `Writer::update` refuses a recovered file unless `update_recovered` is called (spec
   § 7–8; tests `an_unreadable_newest_table_opens_the_older_commit_and_an_update_needs_consent`
   and `a_crash_while_committing_to_a_recovered_file_leaves_the_older_or_the_new_commit`,
   `tests/container.rs` l. 603, 1170). Challenge 1c and 1d of the earlier review are done.
2. One read EIO on a header block no longer hides the other block
   (`one_unreadable_header_block_does_not_hide_the_other`, l. 573) — CORDS' EIO model.
3. Gap: corruption of a **section** in the newest commit (a lost or damaged section write
   behind an intact TOC) is not a fallback case: the file opens at the newest generation
   and the damage shows only at `verify` or use. That is the right behaviour (no silent
   rollback), but the CLI and Python must report it as damage, never as "older data".
   Test: flip a byte in a section of the newest commit, run every read command, expect a
   typed damage error naming the section.

**Safe claims and do-not-claim.** Safe: "treating corruption as a crash rolls back
acknowledged data (CORDS #4: RethinkDB, Kafka)". Do not claim CORDS tested single-file
formats.

**Citation leads.** Bairavasundaram et al. (latent sector errors, SIGMETRICS 2007;
corruption, FAST 2008); Alagappan et al. "Protocol-aware recovery" (FAST 2018);
Prabhakaran et al. IRON file systems (SOSP 2005).

**Decision proposed.** adopt (done for headers/TOC); add the section-damage reporting test.

## georges-2007-rigorous

```yaml
title: Statistically rigorous Java performance evaluation
authors: Andy Georges, Dries Buytaert, Lieven Eeckhout
year: 2007
venue: OOPSLA '07, pp. 57-76
doi: 10.1145/1297027.1297033
record: crossref:10.1145/1297027.1297033 (s2:3fcb3cc3aa4d419bf71078f8ed8e927705a0ab94)
fulltext: https://biblio.ugent.be/publication/417084/file/448219.pdf (open copy per S2; the local file came from buytaert.net per sota-measurement.md row 9)
local: /home/tux/graphlab/papers/measurement/2007-georges-statistically-rigorous.pdf sha256:3b8c18d3fc1e30502772a7303300d3961f13a3fadd25aa5fa3986456ec528726
read: partial
read_parts: [abstract, §1-2 (survey of prevalent methods), §3 statistics (CIs, comparing alternatives, ANOVA), §4 (start-up and steady-state methods), §6.2 classification (Table 4, Fig. 4 text); figures garbled in the extract]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [kalibera-2013-rigorous, kalibera-2012-effectsize, hoefler-2015-benchmarking, laaber-2019-microbenchmarking]
```

**Problem and contract.** Java papers summarise runs by best, mean, median or worst with
no CI. The paper shows how often these "prevalent" methods mislead and proposes CIs of the
mean over VM invocations (start-up) and over invocations of steady-state windows.

**How it works.**
- Start-up: n VM invocations, one iteration each, CI of the mean (t or z for n >= 30).
- Steady state (§ 4.2): per invocation, run iterations until the CoV of the last k
  iterations falls below a threshold (e.g. 0.01 or 0.02); later used with k = 10 and CoV
  < 0.02; CI over the invocations' means.
- Classification (§ 6.2, Table 4): a prevalent method's verdict with a threshold theta is
  "misleading" if the rigorous method finds overlapping CIs, "incorrect" if it ranks the
  other way.

**Results, with their conditions.** GC comparisons; JVMs, benchmarks and machines are listed in § 5
(setup not checked here).
- Survey: of 50 papers, the most used summaries were average (8) and best (10).
- § 6.2.1, Fig. 4 (start-up): prevalent methods are misleading in up to 16% of GC
  comparisons for theta = 1% and 2%, and sometimes incorrect.
- § 6.2.2 (steady state): misleading in more than 20% of cases for theta = 1%, > 10% for
  2%, > 5% for 3%; incorrect "a few percent" for small theta.

**Limits.** Normal-theory CIs of means; the steady-state CoV window is exactly the kind
of heuristic Kalibera-Jones (2013, § 6) and Barrett (2017) show to fail; JVM-specific.

**Takeaways for Everygraph.**
1. "Best of N" misleads: our `glab run` reported the best of 2 in-process iterations and
   the harness then took the median over processes (sota-measurement.md § 3.1, levels).
   Any remaining best-of inside product commands should be replaced by per-iteration
   output, with the harness reducing. Where: kernels' JSON output; issue: the earlier
   review's challenge 10.
2. A fixed threshold without a CI (the old 7% gate) is what this paper measured as
   misleading; we already moved to intervals.

**Safe claims and do-not-claim.** Safe: "summaries without intervals misled in up to 16%
(start-up) and > 20% (steady state, theta = 1%) of comparisons (Georges et al. 2007, § 6.2)".
Do not cite its CoV-window warm-up rule as reliable.

**Citation leads.** Lilja 2000; Jain 1991; Blackburn et al. (DaCapo 2006; "Wake up and
smell the coffee", CACM 2008); Georges et al. 2008 (replay compilation).

**Decision proposed.** adopt (already done for the gate); finish removing best-of inside
commands.

## gladman-2026-libm

```yaml
title: Accuracy of Mathematical Functions in Single, Double, Double Extended, and Quadruple Precision
authors: Brian Gladman, Vincenzo Innocente, John Mather, Katsuhisa Ozaki, Paul Zimmermann
year: 2026
venue: technical report, August 2026 version (living document)
doi: none
record: none fetched (Semantic Scholar rate-limited, OpenAlex daily budget spent); author page members.loria.fr/PZimmermann/papers/accuracy.pdf
fulltext: https://members.loria.fr/PZimmermann/papers/accuracy.pdf
local: /home/tux/graphlab/papers/numerics/2026-gladman-libm-accuracy.pdf sha256:9559545b1a6f445234fb969e7909e50be07f42b00e878d15e4fc2b5264a6a402
read: partial
read_parts: [abstract-quote and intro, §1 (method, run-time dispatch), §2 summary paragraphs, §3 binary64 summary and notes, §4 GNU libc note on Intel vs AMD; per-function tables not re-read (earlier review quotes Table 3)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [brisebarre-2025-correctrounding]
```

**Problem and contract.** Largest known error, in ulps against MPFR, of 13 maths
libraries (GNU libc 2.44, Intel IML, AMD LibM, Newlib, OpenLibm, Musl, Apple, LLVM libc,
MSVC, FreeBSD, ArmPL, CUDA, ROCm) for binary32, binary64, extended and binary128, round to
nearest. Exhaustive for univariate binary32 (upper bounds); search-based elsewhere
(lower bounds).

**How it works.** MPFR reference at higher precision; ulp of the exact result; special
rules for NaN and infinities (§1); a black-box search for the worst inputs where
exhaustive testing is impossible.

**Results, with their conditions.**
- Agreement: IEEE 754-2019 only recommends correct rounding, so "users might get
  different results with different libraries, or different versions of the same
  library" (intro), with cited cases of missed LHC collisions and neuroimaging
  irreproducibility.
- Same library, different hardware (§1): glibc and IML dispatch at run time by CPU
  (FMA, SSE, AVX, AVX2, AVX-512); rsqrt/rcp differ between Intel and AMD, so one binary
  can give different results on two x86-64 machines; glibc extended `expm1l` returned
  different bits on AMD and Intel for the same input (§4 note).
- Progress: for almost all binary32 univariate functions some library is presumably CR
  (§2); in binary64 glibc has ten CR functions and all LLVM libc functions except atan,
  atan2, pow seem CR (§3). CR is reachable "at very low cost" (intro).
- CR integration can regress: glibc 2.44 "yields huge errors for sinh, due to a bug in
  the integration from the CORE-MATH code" (§3).
- From the earlier review (Table 3, binary64): FreeBSD 15.1 `pow` 636 ulp; musl `sin`
  0.831, `cos` 0.834, `atan2` 1.55 ulp.

**Limits.** Lower bounds for binary64; library versions move fast; one rounding mode.

**Takeaways for Everygraph (question 5).**
1. The agreement problem is real between libraries and even between CPUs for one
   library, which is why math.rs pins one pure-Rust `libm` (0.2.16) compiled from one
   source on every target. That removes run-time dispatch and library choice from the
   result. It is enough for ADR 0014 (our runs agree with our runs).
2. Correct rounding would also give agreement with other CR libraries and stability
   across upgrades. The sinh regression shows CR code is not automatically safe to
   adopt: golden vectors (numerics_golden.rs) must stay the guard either way.
3. The pinned crate already ports CORE-MATH `cbrt` (code read). Track which functions
   we call (sin, cos, exp, ln, log2) as they become CR ports; switching each one is a
   `libm` provenance change, so batch them.
4. Avoid `pow` (FreeBSD lineage, 636 ulp): already a rule in math.rs.

**Safe claims and do-not-claim.** Safe: "maths libraries return different results, and
glibc can differ between Intel and AMD CPUs through run-time dispatch (Gladman et al.
2026)". Do not claim our `libm` is correctly rounded, or that its error is known: the
report does not test the Rust `libm` crate.

**Citation leads.** CORE-MATH project (its ref. [35]); Black, Burton, Miller (the
quote in the opening); "Reproducibility of neuroimaging analyses across operating
systems" 2015 (its ref. list; authors not checked); the LHC missed-collisions case (its [7]).

**Decision proposed.** adopt as evidence for R2/R14; monitor CR ports in the pinned crate.

## goldstein-2024-pbt

```yaml
title: Property-Based Testing in Practice
authors: Harrison Goldstein, Joseph W. Cutler, Daniel Dickstein, Benjamin C. Pierce, Andrew Head
year: 2024
venue: ICSE 2024, 1-13
doi: 10.1145/3597503.3639581
record: crossref:10.1145/3597503.3639581
fulltext: https://harrisongoldste.in/papers/icse24-pbt-in-practice.pdf (author's page; local copy from the earlier review)
local: /home/tux/graphlab/papers/testing/2024-goldstein-pbt-practice.pdf sha256:53a63988b0f41deda475aa2ef47c645a93cccd06cad4a1dbbddf1bd80e2ecd3e
read: partial
read_parts: [abstract, §1, §4.3-4.7 (properties, generators, failure, success, trade-offs), §5 research opportunities RO1-RO7, §6 related work skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [claessen-2000-quickcheck, maciver-2020-hypothesis, petrovic-2022-mutation]
cited_by: []
```

**Problem and contract.** How do experienced developers use PBT, and where does it fail them?
Qualitative study: 30 semi-structured interviews at one company (Jane Street, OCaml).
Results are counts of participants who mentioned a theme, not measurements.

**How it works.** Interviews, thematic coding (§3). Findings in §4, research opportunities
in §5.

**Results, with their conditions.** Counts are participants out of 30.
- High-leverage scenarios (§4.3): differential/model-based properties 17, round-trip 11,
  classical algebraic properties 11, "catastrophic failure" (no crash) 7. Mantra (P9): PBT is
  most useful with "a really good abstraction with a complicated implementation".
- Generators (§4.4): 17 needed precondition-satisfying inputs; 19 handwritten, 19 derived;
  writing generators is the main friction; distributions are tuned by guesswork (P20).
- Shrinking (§4.5): judged necessary; hand-written shrinkers break invariants.
- Evaluating tests (§4.6): 11 said they do not think enough about whether tests are adequate;
  methods used: example inspection 8, mutation testing 7, code coverage 2, property coverage 1.
- §5: improve differential testing support, generator tuning, shrinking, and tools to
  evaluate testing effectiveness (RO2, RO5-RO7).

**Limits.** One company, one language, a self-selected sample; no data on bugs found. The
authors acknowledge it. It does not compare PBT with other methods.

**Takeaways for Everygraph.**
1. *Our high-leverage cases match.* Differential properties = the oracle's references (NetworkX,
   igraph, scipy); round-trip = format encode/decode and `.eg` write/read; algebraic = m3-16
   relations. Nothing to change; it confirms the plan's focus.
2. *The weak spot is adequacy, also for us.* Our generators have no distribution report and no
   adequacy measure beyond the six seeded bugs. Combine claessen-2000-quickcheck's tally with
   a periodic cargo-mutants run on the kernels *using only the property tests* (mutation
   score of the PBT suite alone), as 7 participants did by hand. Where: the nightly job.
   Cost: CI time only. Caveat from just-2014-mutants: the score says how well tests react to
   small changes, not that kernels are right.
3. *Shrinking that keeps invariants.* Our spec-based strategies shrink toward smaller valid
   families (the oracle's `strategies.rs` header says so) - this is the property participants
   wanted. Keep relations' follow-up graphs derived from the shrunk spec, so a failing relation
   shrinks too.
4. *Model-based tests for the planner and accountant.* Participants used reference models; our
   memory ledger and planner could have a tiny model (budget arithmetic) checked by PBT.
   Experiment when m3-02 stabilises.

**Safe claims and do-not-claim.** Safe: "in 30 interviews at one firm, differential properties
were the most used form and evaluating test adequacy was a common gap". Do not claim
prevalence outside Jane Street or effectiveness of PBT from this paper.

**Citation leads.** Etna (Shi, Keles, Goldstein, Pierce, Lampropoulos; ICFP experience report,
PACMPL 7, 2023, 10.1145/3607860 [50]; journal version arXiv 2603.27002) - a benchmark for
generator strength; Bornholt et al., "Using lightweight formal methods to validate a key-value
storage node in Amazon S3" (SOSP 2021) [9] - PBT plus mutation testing in industry; "An
empirical evaluation of property-based testing in Python" (2025, 10.1145/3764068; lead from
the area lead, not checked).

**Decision proposed.** adopt (adequacy reporting for property tests); monitor Etna.

## gottesburen-2022-deterministic

```yaml
title: Deterministic Parallel Hypergraph Partitioning
authors: Lars Gottesbüren, Michael Hamann
year: 2022
venue: Euro-Par 2022: Parallel Processing, LNCS 13440, 301–316
doi: 10.1007/978-3-031-12597-3_19
record: crossref:10.1007/978-3-031-12597-3_19 ; arxiv:2112.12704
fulltext: https://arxiv.org/abs/2112.12704 (v1, 23 Dec 2021; text read is the arXiv version)
local: /home/tux/graphlab/papers/kernels/2021-gottesburen-det-mtkahypar.pdf sha256:7598e4f87694d9c1b60b5569bbba5848da6b48f7836d1bd0ca0994680d6cf707
code: https://github.com/kahypar/mt-kahypar (not read)
read: full
read_parts: [§1–5, Alg. 1–4, Fig. 1–7; refinement merge details §3.4 skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [blelloch-2012-internal, bocchino-2009-default]
cited_by: []
```

**Problem and contract.** Deterministic Mt-KaHyPar: same partition for the same input
and seed at any thread count. Three local-moving phases are made deterministic:
community detection (Louvain on the bipartite graph), clustering coarsening, and label-
propagation refinement.

**How it works.** Synchronous local moving (Alg. 2, after Hamann et al. distributed
Louvain): split vertices into sub-rounds with reproducible randomness; in a sub-round
compute each vertex's best move against unmodified state, then approve and apply.
- Random split (§2): 256 fixed chunks regardless of threads; each chunk seeded by (seed,
  first index); 8-bit tags; parallel counting sort by tag gives sub-round boundaries.
- Volume updates (§3.1): float adds are order-dependent, so updates are collected and
  sorted by (community, node), then applied per community; adds and subtractions are
  sorted separately.
- Contraction: remap ids by prefix sum; stable counting sort by community; one thread
  per community aggregates its coarse edges in that order.
- Coarsening (Alg. 4): opportunistic atomic weight, then overweight moves sorted by
  (target, weight, id) and admitted in order. Ties by a hash seeded with the vertex.
- Refinement: approve moves per block pair by a merge-style scan respecting balance.

**Results, with their conditions.** AMD EPYC 7742 (2×64 cores), 1 TB, g++ 9.2 -O3,
94 hypergraphs (set B: VLSI, SuiteSparse, SAT; up to 2·10^9 pins), k ∈ {2, 4, 8, 16, 32,
64}, ε = 0.03, 5 seeds (564 instance/k pairs in the comparisons).
- Sub-rounds (§4.4, Fig. 1): "the number of sub-rounds either does not affect solution
  quality, or using fewer sub-rounds even leads to better quality". Coarsening: 2 best
  in quality but 12% slower than 3 (oscillation slows convergence); 3 chosen.
  Preprocessing (Louvain): little quality effect; 16 kept because their float-update
  sort gets slower with more vertices per sub-round. Refinement: 1 narrowly best.
- Self-relative speedup, full run (§4.5): geometric mean 3.91, 7.04, 12.79, 21.32, 28.73,
  29.09 at 4, 8, 16, 32, 64, 128 threads; maxima 4.9, 8.7, 15.8, 29.1, 48.9, 72.6.
- Det (SDet) vs non-det (S) at 64 threads (Fig. 6): S faster on all but 158 of 564
  instances and "never by a factor of more than 2". Quality: S slightly better; the
  biggest loss is in coarsening; deterministic preprocessing even improves quality (§4.7).

**Limits.** Partitioning, not modularity-maximizing Leiden; the det vs non-det gap is
for the whole pipeline (initial partitioning and FM are shared); quality is measured as
connectivity, not modularity. Float volume updates are
made deterministic by sorting, which costs O(n log n) per sub-round.

**Takeaways for Everygraph (question 2).** (Corrected 2026-11-30, round 2, after
r3-communities §2.5, which read this paper in full.)
1. Same design as our deterministic Leiden (sub-rounds, frozen state, ordered commits).
   The "≤ 2×" is for the **whole partitioner** (§4.6: the non-deterministic Mt-KaHyPar-S
   is faster on all but 158 of 564 instances and never by more than 2×; no geometric mean
   given), where local moving is a minority of the time; it is not the price of
   deterministic local moving alone. They use 16 sub-rounds for Louvain preprocessing,
   3 for coarsening and 5 for refinement; we use clamp(next_pow2(n_level/65,536), 4,
   1,024), i.e. 64–128 on lj/orkut. Fewer sub-rounds are not a free lever for us: forced
   to 4–16, our work rose 1.4–2.3× (lab m1-04, as r3 reports). The sweep stays useful
   only beside a phase profile of each sub-round (r3's E1).
2. Their 256-chunk tag split is a parameterless, thread-independent shuffle; ours draws
   per node or per group of 16 with Philox: equivalent determinism; no change.
3. Our commits are cheaper than theirs: fixed-point i64 volumes need no sort
   (hallberg-2014-integer). So the sort they pay is not our cost.
4. Watch the multi-socket note: speedups flatten past 64 threads (second socket). On a
   7950X (one socket, 16 cores) this does not explain our plateau at 8 threads.

**Safe claims and do-not-claim.** Safe: "the deterministic Mt-KaHyPar partitioner was
never more than 2× slower than its non-deterministic version on 564 instances at 64
threads (Gottesbüren and Hamann 2022, §4.6)". Do not say "deterministic local moving costs
≤ 2×" (the ratio is for the whole partitioner), and do not claim Leiden can reach it.

**Citation leads.** Hamann et al. 2018 (distributed synchronous Louvain); Gottesbüren et
al. ALENEX 2025 "Deterministic Parallel High-Quality Hypergraph Partitioning" (doi
10.1137/1.9781611978759.17; local kernels/2025-gottesburen-detjet.pdf, DetJet); BiPart
(Maleki et al. PPoPP 2021); Cong and Bader 2005 random permutation.

**Decision proposed.** experiment, inside r3's E1: a phase profile per sub-round; the
sub-round count sweep only as a secondary arm (our lab already measured that fewer
sub-rounds cost more work).

## groce-2012-swarm

```yaml
title: Swarm Testing
authors: Alex Groce, Chaoqiang Zhang, Eric Eide, Yang Chen, John Regehr
year: 2012
venue: ISSTA 2012, 78-88
doi: 10.1145/2338965.2336763
record: crossref:10.1145/2338965.2336763
fulltext: https://www.cs.utah.edu/~regehr/papers/swarm12.pdf (authors' page; local copy from the earlier review)
local: /home/tux/graphlab/papers/testing/2012-groce-swarm.pdf sha256:d94f33335e555012a2e0669e9800a7e6e0ce5da45593e5747b4b212499470805
read: full
read_parts: [§1-3 (3.1 YAFFS2 Tables 1-3, 3.2 Csmith Table 4, 3.3 Sglib Table 7, 3.4 threats), §4 skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [zhou-2021-foundationdb]
```

**Problem and contract.** Random testers usually let every test use every feature (API call,
language construct). Swarm testing instead draws many *configurations*, each omitting a random
subset of features (coin toss per feature), and splits the budget evenly across them (§2).
Claim: more diverse tests, more coverage, more faults, at equal budget.

**How it works.** Two mechanisms (§2): *active suppression* - a feature prevents a behaviour
(pop prevents stack overflow; close prevents a file-descriptor exhaustion bug); *passive
suppression* - features crowd each other out of a finite test. Any k features appear together
in at least one of n configurations with probability 1 - (1 - 0.5^k)^n: with n = 100, 95% for
k = 5; with n = 1,000, 95% for k = 8 and 60% for k = 10 (§2.1). A fresh random configuration
per test is "maybe the best practice when it is possible" (§2.3).

**Results, with their conditions.**
- Stack with a 32-element overflow bug: 1 in 370,000 tests trigger it with equal push/pop;
  about 1 in 16 with swarm (Fig. 1).
- YAFFS2 (15 KLOC), 72 h each arm, 532 sampled mutants: swarm killed every mutant CD killed,
  plus 3 (first experiment) and 2 (second); swarm ran 154 fewer tests; CD covered a few more
  blocks, mostly in rename (Table 1).
- Csmith on 17 versions of 5 C compilers, one week each arm on one machine: 104 vs 73 distinct
  crash messages (+42%); counting only the most buggy version per compiler, 56 vs 37 (+51%);
  swarm had 30% fewer crashing tests overall (Table 4, §3.2).
- Sglib red-black tree (476 LOC, 7 features, length-10 tests): a set of 20 coin-toss
  configurations was worse than the default on every metric; a set of 10 was better (Table 7).

**Limits.** Authors: a feature that holds most complexity (rename) should get p > 0.5; bad
small sets hurt (Table 7); "distinct crashes" are counted by crash messages, an over-count the
authors partly correct. Mine: Csmith is one week, one run per arm; the statistics are over seven
24-hour slices of the same runs, not independent campaigns (klees-2018-fuzzing).

**Takeaways for Everygraph.**
1. *Swarm for graph generators.* Features = decorations and shapes: kept loops, parallel
   events, reciprocal arcs, isolates, weights (dyadic/real), timestamps, shuffled ids/rows,
   hubs near chunk boundaries, unions of components. Our `arb_decorations` already draws each
   decoration per case (0..4 counts, coin-toss bools), which is close to "a fresh
   configuration per test". What is missing: (a) omission of *families* (all cases in a run
   from 2-3 families), (b) loops kept at 15% only (`arb_spec`), so loop-heavy cases are rare.
   Change: per test, coin-toss a feature mask and draw only from enabled families and
   decorations. Where: `crates/everygraph-oracle/src/strategies.rs`. Cost: ~40 lines.
2. *Configurations of the engine too.* Thread counts, chunk sizes, storage sources, budgets:
   the determinism grid already enumerates them; swarm says sample *subsets* per test rather
   than the full grid every time, when the grid is too large for CI.
3. *Hundreds, not tens.* Table 7: use a fresh mask per case, never a fixed small set.
4. Cheapest test: run the six `toy.rs` bugs and a cargo-mutants sample of one kernel under
   current strategies and under swarm masks, equal case count; compare kills.

**Safe claims and do-not-claim.** Safe: "omitting random feature subsets per test found 42%
more distinct compiler crash messages than the tuned default in one week of Csmith". Do not say
swarm always helps (Table 7) or that crash-message counts are bug counts.

**Citation leads.** (titles from memory, verify) Groce et al., "Help, help, I'm being
suppressed!" (ISSTA 2013, triggers and suppressors); Alipour et al., directed swarm testing
(ISSTA 2016); FoundationDB's swarm use (zhou-2021-foundationdb, verified there).

**Decision proposed.** adopt (per-test feature masks in the oracle strategies), then measure.

## gunawi-2008-eio

```yaml
title: "EIO: Error Handling is Occasionally Correct"
authors: Haryadi S. Gunawi, Cindy Rubio-González, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau, Ben Liblit
year: 2008
venue: FAST 2008 (6th USENIX Conference on File and Storage Technologies)
doi: none (USENIX open access; https://www.usenix.org/conference/fast-08/eio-error-handling-occasionally-correct)
record: s2:232ac001bcd047ae90735980c2f913bd0aef9bd9 (DBLP conf/fast/GunawiRAAL08)
fulltext: USENIX open PDF (copy taken by the earlier review)
local: /home/tux/graphlab/papers/testing/2008-gunawi-eio.pdf sha256:a387702f604b316b632a05aadd80bb74991d14e9147f55f06d9b61613965b3bc
read: partial
read_parts: [abstract, §1, §2 (EDP analysis), §4.1–4.3 (Tables 2 and 4, Fig. 6, examples: journal_recover, nfsd sync)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [rebello-2020-fsync]
```

**Problem and contract.** Do Linux file systems and storage drivers propagate error
codes (EIO, ENOMEM, …) or drop them? Static dataflow analysis (EDP) over Linux 2.6
file systems (51 directories) and 3 storage driver families.

**How it works.** EDP marks where error codes are generated, builds the call graph with
function pointers resolved, and flags "bad calls": a callee that can return an error
whose result the caller does not save.

**Results, with their conditions.** 1153 of the calls that propagate errors (13%) drop
them (abstract). Table 4: read-type calls drop errors 4.3% of the time; write-type calls
(write + sync + wait) 19.6% (sync 29.7%, wait 38.6%, write 13.4%);
`filemap_fdatawait` 75.9%, `filemap_fdatawrite` 63.8%, `sync_blockdev` 71.4%.
Examples: ext3 `journal_recover` ignores EIO from `sync_blockdev`; NFS server `dosync`
drops write failures, so clients never see them. Fig. 6: bad calls are not corner cases
(many callees are ignored consistently).

**Limits.** Static and unsound; some drops may be intentional; Linux 2.6 C code.

**Takeaways for Everygraph.**
1. Rust's `#[must_use]` on `Result` makes a silently dropped error a warning, but
   `let _ =`, `.ok()` and `unwrap_or_default()` still drop it. A grep of non-test code
   in `everygraph-io`, `-format`, `-ingest`, `-cli` (2026-11-30) finds drops only on
   stdout/stderr and `String` writes (e.g. `cli/src/ingest.rs` l. 215, 318: the JSON
   report to stdout). A report written to a full disk through a pipe would be lost
   without an exit code. Small; fix or document.
2. Sync and wait paths are where errors are lost (Table 4). Our error sweep covers them
   (`format/tests/faults.rs`: every op fails once, and the test asserts the error reaches
   the caller: "never in success"). Extend the same sweep to every writer of a durable
   file: spill logs, `table.rs` (`sync_all` l. 375), the egmap writer, and later the
   m2-13 manifest. The map and hierarchy tests already use `Faulty` (community/tests,
   map/tests).
3. Cheapest guard against new drops: clippy `let_underscore_must_use` (restriction lint)
   on the I/O crates.

**Safe claims and do-not-claim.** Safe: "in Linux 2.6 file systems, 19.6% of write/sync/
wait calls dropped error codes vs 4.3% of reads (Gunawi et al. 2008, Table 4)". Do not
apply the rates to Rust code.

**Citation leads.** Rubio-González et al. "Error propagation analysis for file systems"
(PLDI 2009); Prabhakaran et al. IRON (SOSP 2005); Jana et al. EPEx (USENIX Security 2016).

**Decision proposed.** adopt takeaways 2–3; fix the stdout report drop as a small issue.

## hallberg-2014-integer

```yaml
title: An order-invariant real-to-integer conversion sum
authors: Robert Hallberg, Alistair Adcroft
year: 2014
venue: Parallel Computing 40(5-6), 140–143
doi: 10.1016/j.parco.2014.04.007
record: openalex:W2083835126
fulltext: adcroft.github.io (author copy, per earlier review)
local: /home/tux/graphlab/papers/numerics/2014-hallberg-order-invariant-integer-sum.pdf sha256:fec3cc02fcd6b9eece1ac23690b54fe8ca40e78afc72b34bc16365698125ee9a
read: full
read_parts: [§1–3, Tables 1–3]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Problem and contract.** Global sums in an ocean/climate model that do not depend on
the processor count or the domain decomposition. Each real is converted to N signed
64-bit integers of M useful bits each (fixed point); integer sums are exact in any order;
the result is converted back once. Values below the grid lose precision at conversion;
there is no other error.

**How it works.** r = Σ_i a_i·2^((i − N/2)·M), M < 63 (eq. 1). Conversion: for i from N−1
down, a_i = (long)(r·2^-(…)), r −= a_i·2^(…): 2N real multiplies and N real subtractions,
then N integer adds (§2). Each a_i stays below 2^M, so 2^(63−M) − 1 values can be added
before any carry; carry is done once at the end, then the representation is made
canonical (all a_i of one sign) before conversion back, or the rounding would differ.
Table 1: M = 46 allows 131,071 summands without carry. N = 6, M = 46 covers more than the
binary32 range; N = 2 suffices if the magnitude is known in advance (§2).

**Results, with their conditions.** Table 3: Cray XT6, global sums of a 360×180 array
of doubles, 24,000 times, MPI, 5 trials:
| | 72 cores | 648 cores |
|---|---|---|
| direct sum | 0.98 s | 2.22 s |
| integer sum N = 3 | 10.4 s (10.5×) | 5.0 s (2.2×) |
| integer sum N = 6 | 21.1 s (21×) | 8.1 s (3.5×) |
| gather to one rank | 3,247 s | ~1.8·10^6 s (extrapolated) |
Model: "between 2N and 4N times" a float sum when compute bound, much less when memory or
communication bound (§3). In the GOLD ocean model, conservation of water and salt could
be checked to 1 part in 10^18, up to 3 orders of magnitude better than with float sums.

**Limits.** Short paper; one test array; the range and precision must be chosen per
application; no overflow detection is described beyond the carry-bit budget. The cost
ratios are for a small array (64,800 values per sum), where the conversion dominates.

**Takeaways for Everygraph.**
1. This is exactly the mechanism of our schedule-dependent sums: Leiden's fixed-point
   i64 weights and gains (N = 1; crates/everygraph-community/src/weights.rs, level.rs
   GAIN_SCALE = 2^-50). With N = 1 and the scale chosen once from the exact total, the
   cost is one multiply and round per weight at load, then one integer add or atomic
   add per update: the cheapest order-free mechanism known. Keep it (sota-numerics R5).
2. Their 2N–4N factor is the conversion cost; we pay it once per edge at level 0, not
   per update. So the per-update cost equals an integer add, which is cheaper than an
   f64 CAS loop on x86 (inference; no atomic float add on x86).
3. The canonical-form step before conversion back (§2) applies to any multi-limb
   variant (sota-numerics option D, i128 or two limbs): carry and normalize sign before
   `as f64`, or two equal sums can round differently. Add a test if option D is built.
4. Their "conservation to 1e-18" use maps to our "parent total = sum of children" check
   at every map level: compare integer totals, not floats.

**Safe claims and do-not-claim.** Safe: "integer (fixed-point) sums are exact in any
order and are used in production climate models (Hallberg and Adcroft 2014)". Do not
quote 10.5× as a general cost: it is a 64,800-element MPI sum on 72 cores.

**Citation leads.** Robey et al. 2011 Parallel Computing ("In search of numerical
consistency"); He and Ding 2001 (double-double sums); Villa et al. CUG 2009; MOM6
`mpp_reproducing_sum` implementation (GFDL, code not read).

**Decision proposed.** adopt (already adopted for Leiden weights; extend R5 wording to
cite it as prior art and to require the canonical-form step for multi-limb sums).

## hernandez-2025-frontier

```yaml
title: Fine-Grained Application Energy and Power Measurements on the Frontier Exascale System
authors: Oscar Hernandez, Wael Elwasif
year: 2025
venue: Proceedings of the Cray User Group (CUG '25), ACM, pp. 135–146
doi: 10.1145/3757348.3757363
record: crossref:10.1145/3757348.3757363 (via doi.org content negotiation)
fulltext: https://cug.org/proceedings/cug2025_proceedings/includes/files/pap151s2-file1.pdf
local: /home/tux/graphlab/papers/r7-trust/2025-hernandez-frontier-energy.pdf sha256:3aa8083f78ee5464e6d544dc0035fc24cc74d960ce8052d8a3f39c6d702b9e07
read: partial
read_parts: [abstract, §1, §2.4 RAPL, §3.1 target system, §3.3 RAPL evaluation, §3.4 HPL text (figure traces described in text only)]
retrieved: 2026-11-30
area: r7-trust
cites: [schone-2021-zen2]
cited_by: []
```

**Problem and contract.** A tool chain (PAPI components, Score-P plugins) that puts RAPL,
rocm_smi and the out-of-band cray_pm sensors on one trace on Frontier. One AMD EPYC 7A53
"Trento" (Zen 3 class, 64 cores) and four MI250X per node (§3.1).

**How it works.** BLIS DGEMM over matrix ranks 2 to 16384, three runs each; RAPL Package0
and PP0 energy turned into power; compared visually with cray_pm CPU and memory power
(≈100 ms sensors) in Vampir (§3.3, Fig. 3).

**Results, with their conditions.** "While RAPL significantly overestimates power
consumption, it accurately captures the same power trends observed with cray_pm CPU
power" (§3.3). No number is given for the overestimate. Their own conclusion (§2.4): RAPL
is useful for relative trends, not for "precise system-level energy accounting".
Per-core hwmon energy needs elevated privileges and was not used (§2.4).

**Limits.** Qualitative only: no table, no error, no repetitions statistics. The
reference (cray_pm) is itself a vendor sensor at the socket, not a calibrated meter.
Server Zen 3, not desktop Zen 4. A workshop-style user-group paper.

**Takeaways for Everygraph.** Second, independent sign (after schone-2021-zen2 on Zen 2)
that AMD RAPL package values carry a large absolute bias but follow the shape of power.
Direction differs: Zen 2 read low against AC, Trento read high against cray_pm. So any
m9-17 energy number must be a same-machine ratio, labelled "RAPL package, modelled".

**Safe claims and do-not-claim.** Safe: "on Frontier's Zen 3 CPUs, RAPL package power
followed the trend of socket sensors but overestimated them (Hernandez and Elwasif 2025)".
Do not quote a percentage error: the paper gives none.

**Citation leads.** arXiv 2604.06056 (follow-up on MI250X/MI300A nodes; not read).

**Decision proposed.** adopt as supporting evidence for the "ratio only" rule.

## hoefler-2015-benchmarking

```yaml
title: "Scientific benchmarking of parallel computing systems: twelve ways to tell the masses when reporting performance results"
authors: Torsten Hoefler, Roberto Belli
year: 2015
venue: SC '15 (International Conference for High Performance Computing, Networking, Storage and Analysis)
doi: 10.1145/2807591.2807644
record: crossref:10.1145/2807591.2807644
fulltext: local copy fetched for the earlier review (sota-measurement.md row 1; author version dated 2017-01-25 with an erratum note); source URL not recorded there
local: /home/tux/graphlab/papers/measurement/2015-hoefler-scientific-benchmarking.pdf sha256:1b5e6210d83c87f7eae495dd518e78b2be4a17bb2a71f820a59ce6c962a3051e
read: partial
read_parts: [abstract, survey summary (Table 1 text), rules 1-12 and the prose around them (statistics of normal and non-normal data, comparison, experimental design, number of measurements); plots and § on parallel time measurement skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [georges-2007-rigorous, kalibera-2013-rigorous, mytkowicz-2009-wrongdata]
cited_by: [raasveldt-2018-fair, papadopoulos-2019-principles]
```

**Problem and contract.** A rule book for reporting HPC performance so that a reader can
interpret it ("interpretability", weaker than reproducibility). It surveys 95 papers
(stratified random sample of HPDC, SC and PPoPP, 2011-2014) and gives 12 rules. No new experiment method; examples are
ping-pong latencies and reductions on Piz Dora, Piz Daint and Pilatus.

**How it works.** The rules that matter for a benchmark harness:
- Rule 1: state the speedup base (best serial or one parallel process) and its absolute time.
  Generalised: "never report ratios without absolute values".
- Rule 4: do not summarise ratios; summarise costs or rates; geometric mean only as a fallback.
- Rule 5: say if data is deterministic; else report CIs. Rule 6: do not assume normality
  without a check (Shapiro-Wilk plus Q-Q plot); 30-40 samples are not enough for the CLT
  in their data (Fig. 2).
- Median CI by ranks (Le Boudec), using a normal approximation with z(alpha/2) (formula
  garbled in the text extract; not quoted). The text says rank statistics need i.i.d. data.
- Rule 7: compare by non-overlapping CIs or ANOVA / Kruskal-Wallis; effect size suggested.
- Rule 9: document all varying factors; rule 10: report how parallel times are summarised.
- Number of measurements: for non-normal data, recompute the CI after every k runs and stop
  when it is narrow enough; "n > 5 measurements are needed to assess confidence" (the
  paragraph before § 5).

**Results, with their conditions.** Survey only. "Only two out of 95 papers report
confidence" intervals; 15 of 39 speedup papers (38%) omit the base's absolute time; none of
the 95 compare medians in a statistically sound way. Fig. 7 example: 10 repetitions gave a
95% CI within 5% of the mean.

**Limits.** No evidence that the rules change conclusions; no treatment of order, layout
or warm-up bias; the rank formula is the normal approximation (the paper says exact
intervals cannot be computed - an exact binomial rank interval exists and is what we use).
"Non-overlapping CIs" is a conservative and low-power comparison (it is also the test
Abedi-Brecht and Laaber use).

**Takeaways for Everygraph.**
1. Already met: median with rank CI (crates/everygraph-bench/src/harness/stats.rs uses the
   exact binomial form, which is stricter than the paper's), 6 repetitions default, ratios
   with intervals in `report --compare`.
2. Not met: adaptive stopping ("measure until the CI is within x%"). The harness prints
   `n for ±2%` but does not stop or extend a case by itself. Cheap: a `--target` mode that
   adds rounds until every case's 95% interval is within ±h or a cap is hit. Test: on
   kernels-orkut, compare the total time of fixed n = 6 with adaptive h = 2%.
3. Rule 1 / rule 4 for public pages (m8-03): every ratio next to both absolute times;
   geometric mean only of ratios across cases, and say so.

**Safe claims and do-not-claim.** Safe: "we report medians with exact rank intervals as
Hoefler and Belli's rules 5-7 ask". Do not claim the rules guarantee correct conclusions,
or that "n > 5" is a sufficient count (it is a floor for any interval).

**Citation leads.** Le Boudec, Performance Evaluation of Computer and Communication
Systems (2010), App. A; Kruskal-Wallis; Koenker quantile regression; Bailey "twelve ways to
fool the masses" (1991); Hunold and Carpen-Amarie on MPI benchmarking reproducibility.

**Decision proposed.** adopt (already largely adopted); experiment with adaptive stopping.

## hua-2023-gdsmith

```yaml
title: "GDsmith: Detecting Bugs in Cypher Graph Database Engines"
authors: Ziyue Hua, Wei Lin, Luyao Ren, Zongyang Li, Lu Zhang, Wenpin Jiao, Tao Xie
year: 2023
venue: ISSTA 2023, 163-174
doi: 10.1145/3597926.3598046
record: crossref:10.1145/3597926.3598046 (also s2:6c755fc901d0b41a5d73c265f64a5aacf62e83b8; arxiv:2206.08530)
fulltext: https://arxiv.org/pdf/2206.08530v1 (preprint "GDsmith: Detecting Bugs in Graph Database Engines", June 2022, 12 pp.; NOT the ISSTA version)
local: /home/tux/graphlab/papers/r7-trust/2022-hua-gdsmith-arxiv.pdf sha256:5744aff153dbd66043d89de5f29f206424faa4636a174811f1b40e27be84ff58
read: partial
read_parts: [preprint: abstract, §1, §3 (Alg. 1, §3.1-3.5), §4 (RQ1-RQ4, Table 3)]
retrieved: 2026-11-30
area: r7-trust
cites: [mckeeman-1998-differential, rigger-2020-norec, rigger-2020-tlp, rigger-2020-pqs]
cited_by: [zhuang-2023-gamera]
```

**Problem and contract.** Random testing of Cypher engines (Neo4j, RedisGraph, Memgraph).
Three generator problems: semantic validity, non-empty results, behaviour diversity. Oracle:
differential testing - cross-engine, cross-version, or cross-optimization (same query, two
instances, compare results); crashes and exceptions count too (§3, §3.5).

**How it works.** Alg. 1: random schema and property graph; queries from a context-free
*skeleton* grammar (clause sequence with holes), holes completed with schema-aware values
(§3.2); queries with non-empty results go to a pool and are structurally mutated; a
property-key frequency table steers completion toward rarely used keys (§3.4). To avoid false
alarms it never generates SKIP without ORDER BY, integer overflow, or division by zero, and
returns few scalar expressions (§3.5). Built on the SQLancer framework, 12K lines of Java.

**Results, with their conditions (preprint).** Laptop i7-8565U, 16 GB, Windows 11 (§4.1).
27 new bugs on released versions: 9 error, 18 wrong-result; 7 fixed, 7 confirmed, 13 reported
(Table 3); 17 by cross-engine, 18 by cross-version oracle (overlapping). Ablation on Neo4j,
one 30-minute run per variant: full GDsmith 3 unique bugs, no mutation 1, no feedback 2,
grammar-only baseline 0 (§4.2.5, §4.3). Non-empty result rate 65-74% vs 25-57% for the
baseline at query length 3-6 (Fig. 3). The confirmed examples all use 1-2 node graphs
(§4.4.2: `CREATE (n), (n1)`, `CREATE (n)`).

**Limits.** Authors: needs two engines or versions; undefined behaviour excluded by
construction. Mine: the ablation is one 30-minute run per arm, no repetitions (Klees criteria
not met, klees-2018-fuzzing); "graph mutation score" (kill 50 graph mutants made by deleting
one property) is a nice adequacy idea, but the evidence is one setup: 26 for GDsmith, about
29 without mutation and about 15 without feedback (my arithmetic from the percentages in
§4.2.4), 5 for the baseline.
Gamera (zhuang-2023-gamera) could not count GDsmith's true positives and found GDsmith misses
graph-structure logic bugs; GDsmith finds Cypher-semantics divergences Gamera misses.

**Takeaways for Everygraph.**
1. Little transfers now: we build no Cypher engine (ADR 0021: GQL/Cypher later via LadybugDB
   or Grafeo, #110). For #110, the cheap oracle is GDsmith's *cross-version* one: the same
   generated query on our adapter and on the engine's native storage. Where: #110 test plan.
2. Its cross-version oracle is what our golden files already do for kernels (`oracle/README.md`,
   golden files); nothing to add.
3. "Graph mutation score" transfers as a measure for the view/query test generators: delete one
   property value or edge from the graph, check that some generated query or view result
   changes. Cheap, reference-free generator adequacy (Goldstein's gap, goldstein-2024-pbt).
   Experiment only if m7 generators are written.
4. Bugs were found on tiny graphs; consistent with GSlicer and GraphFuzz; supports the
   bounded-exhaustive tier in sota-testing.md Challenge 7.

**Safe claims and do-not-claim.** Safe: "skeleton-plus-completion generation with differential
oracles found 27 bugs in three Cypher engines (preprint)". Do not quote the ISSTA version's
numbers (not read); do not claim the ablation shows significance.

**Citation leads.** ISSTA 2023 version (ACM 403; Bronze OA per Semantic Scholar:
https://dl.acm.org/doi/pdf/10.1145/3597926.3598046); artifact github.com/ddaa2000/GDsmith;
Grand (10.1145/3533767.3534409); "Mozi"/"GDBMeter"-style GQL testers 2024-2026.

**Decision proposed.** defer to #110 (GQL through an embedded engine); then cross-version
differential testing on our adapter.

## iosup-2016-graphalytics

```yaml
title: "LDBC Graphalytics: A Benchmark for Large-Scale Graph Analysis on Parallel and Distributed Platforms"
authors: Alexandru Iosup, Tim Hegeman, Wing Lung Ngai, Stijn Heldens, Arnau Prat-Pérez, Thomas Manhardto, Hassan Chafi, Mihai Capotă, Narayanan Sundaram, Michael Anderson, Ilie Gabriel Tănase, Yinglong Xia, Lifeng Nai, Peter Boncz
year: 2016
venue: PVLDB 9(13)
doi: 10.14778/3007263.3007270
record: crossref:10.14778/3007263.3007270
fulltext: https://www.vldb.org/pvldb/vol9/p1317-iosup.pdf
local: /home/tux/graphlab/papers/r7-trust/2016-iosup-graphalytics.pdf sha256:0ec3a034fd92d1259f70a710c5cb4b1eb1008547ee36ddc8156a2d2576634345
read: partial
read_parts: [abstract, §1–2 (requirements, workload, metrics, SLA, validation, renewal), §3 architecture, §4 experiment list (Table 6), §4.6–4.7 (stress test, variability; Tables 10–11)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Problem and contract.** A graph-analysis benchmark for many platform types: six core
algorithms (BFS, PageRank, WCC, CDLP, LCC, SSSP), real and synthetic datasets in scale
classes, rules for what is timed, a validity check of outputs, and a renewal process every
two years.

**How it works.** Metrics (§ 2.3): upload time, makespan (whole job), processing time
T_proc (the algorithm only), EPS and EVPS (edges, or edges plus vertices, per second of
T_proc), and the coefficient of variation of T_proc for variability. **SLA**: a job
fails if its makespan exceeds 1 hour or it crashes (e.g. insufficient resources).
**Auto-validation**: every output is compared with a reference output under an
algorithm-specific rule (PageRank: 0.01% error in this version).

**Results, with their conditions.** Six platforms (Giraph, GraphX, PowerGraph, GraphMat,
OpenG, PGX) on a cluster and single machines; stress test = the smallest dataset that
breaks the SLA (Table 10); variability CV of T_proc 1.5–8.0% (Table 11, BFS, 1 and 16
machines; values read from the table, not re-derived).

**Limits.** 2016 platforms; the specification v1.0.5 (2023) has later match rules
(the earlier review read those). Single numbers per configuration; CV, not intervals.

**Takeaways for Everygraph.**
1. **A failure is a result**, by rule: the SLA turns OOM or timeout into "did not complete"
   that is reported. m8-03 and m3-12 already say so; profiles (dolan-2002-profiles) are a
   way to aggregate it.
2. **The stress test** ("smallest dataset that breaks") is the dual of our capacity curve
   ("smallest budget that works"): report both per tool.
3. Validation before timing is level with our references runner (PR #250 `validate`).
   Use the spec v1.0.5 rules, not this paper's 0.01%.
4. EVPS is the throughput figure Graphalytics readers expect; report it beside T_proc
   for the Graphalytics workload only (m8-11).

**Safe claims and do-not-claim.** Safe: "Graphalytics separates load, makespan and
processing time, validates every output and counts SLA breaks as failures." Do not call
our runs LDBC results (audited results only).

**Citation leads.** Graphalytics spec v1.0.5 (arXiv 2011.15028); Mehrotra et al. SoK 2024;
Meng et al. SIGMOD 2025; GAP (Beamer 2015); Graph500.

**Decision proposed.** adopt (already planned in m8-03/m8-11); add the stress-test dual to
the capacity curve.

## jiang-2024-graphgenie

```yaml
title: Detecting Logic Bugs in Graph Database Management Systems via Injective and Surjective Graph Query Transformation
authors: Yuancheng Jiang, Jiahao Liu, Jinsheng Ba, Roland H. C. Yap, Zhenkai Liang, Manuel Rigger
year: 2024
venue: ICSE 2024
doi: 10.1145/3597503.3623307
record: crossref:10.1145/3597503.3623307 (DOI printed on the paper)
fulltext: https://yuanchengjiang.github.io/docs/GraphGenie-ICSE24.pdf (authors' copy)
local: /home/tux/graphlab/papers/r7-trust/2024-jiang-graphgenie.pdf sha256:a0eb8a4ac73c7ce2c6973a2b6739dda0778ecb440118037cd9ad4a87e358dbf3
read: partial
read_parts: [abstract, §1, §3 overview of the transformations, §4 research questions and comparison with Grand and GDBMeter]
retrieved: 2026-11-30
area: r7-trust
cites: [rigger-2020-tlp]
cited_by: []
```

**Problem and contract.** Logic bugs in graph databases (Cypher/Gremlin engines). From a
query Q with a graph pattern, derive Q′ by an injective or surjective mapping of the
pattern's directed edges, so that results are equal, or a subset or superset of Q's.

**How it works.** Pattern-level rewrites (split a path, generalize a label or a direction,
add a redundant pattern), schema-aware generation, result-set comparison.

**Results, with their conditions.** Six GDBMSs; 25 unknown bugs: 16 logic, 3 internal
errors, 6 performance issues (abstract). Against baselines: Grand (differential testing
across GDBMSs) had a false-alarm rate "over 80%"; GDBMeter (query partitioning) missed 6
logic bugs GraphGenie found (§ 1, § 4).

**Limits.** Declarative graph query languages only; the bug counts depend on campaign
length and on engine maturity.

**Takeaways for Everygraph.** Our query layer (ADR 0021, m7: traversal API, BFS between
nodes, k-hop neighbourhoods, views) has the same structure on a small scale: a query with
fewer constraints must return a superset (k-hop with k+1 ⊇ k; a view filter dropped ⊇;
undirected traversal ⊇ directed). These are one-line relations once m7's queries exist.
Differential testing across other graph systems gives many false alarms (Grand, > 80%) —
prefer self-relations over cross-system diffs for queries, and keep cross-system diffs
for kernels whose semantics we pinned (`oracle/SEMANTICS.md`).

**Safe claims and do-not-claim.** Safe: "pattern-transformation relations found logic bugs
in graph databases without false alarms, where cross-system differential testing had many."
Do not transfer bug counts to a kernel library.

**Citation leads.** Grand (ISSTA 2022); GDBMeter (ISSTA 2023); GDsmith (ISSTA 2023); Gamera
(PVLDB 2023); "Testing graph database systems with graph-state persistence oracle"?
(search); Kùzu's own testing.

**Decision proposed.** defer to m7 (queries); then adopt the superset relations.

## jung-2026-miri

```yaml
title: "Miri: Practical Undefined Behavior Detection for Rust"
authors: Ralf Jung, Benjamin Kimock, Christian Poveda, Eduardo Sánchez Muñoz, Oli Scherer, Qian Wang
year: 2026
venue: POPL 2026 (PACMPL 10, POPL, art. 48)
doi: 10.1145/3776690
record: crossref:10.1145/3776690 (DOI printed on the paper)
fulltext: https://research.ralfj.de/papers/2026-popl-miri.pdf
local: /home/tux/graphlab/papers/r7-trust/2026-jung-miri.pdf sha256:2245db3aeef6da10d89061a47c5df945378376f154784871237d6c2f1918529c
read: partial
read_parts: [abstract, §1, §2 (what Miri checks; limits as a testing tool), §5 (intrinsics, FFI), §6 evaluation (Fig. 7 results over the registry, overhead), §7 bugs found (Fig. 10)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Problem and contract.** Detect all de-facto Undefined Behavior of a deterministic Rust
execution: out-of-bounds and use-after-free with provenance, invalid values, aliasing
violations (Stacked or Tree Borrows), data races, weak-memory behaviours (sampled).

**How it works.** An interpreter of Rust's MIR with an instrumented memory model; shims for
common OS APIs; implementations of 100+ x86 vendor intrinsics (§ 5); random scheduling and
weak-memory exploration per seed.

**Results, with their conditions.** Over the test suites of more than 100,000 crates: 70.3%
of tests pass, 22.5% fail (UB, unsupported operation or assertion), 7.2% time out (Fig. 7b;
60 s per test, 1 h and 8 GiB per crate, AMD 3970X). Per crate: 7.8% show UB, 21.7% hit an
unsupported operation. Overhead: about 3,000× native, up to about 7,000× at the largest
input (§ 6), "too slow for typical fuzzing setups".

**Limits.** Only executed paths; only the schedules and weak-memory outcomes sampled;
FFI and many syscalls unsupported; too slow for large inputs.

**Takeaways for Everygraph.** We run Miri with many seeds on `par::` and `edge_map::`
under Tree Borrows (`determinism.yml`, `ci.yml` sanitizers) — **level** with the paper's
recommended use. Two gaps: (1) the SIMD decoder (`everygraph-format/src/adjacency/simd.rs`) has scalar, SSSE3, NEON
and wasm `simd128` paths; CI runs Miri on the scalar and SSSE3 paths (`ci.yml`, sanitizers job,
`RUSTFLAGS=-C target-feature=+ssse3`). The NEON and `simd128` paths never run under Miri.
Options: `cargo miri --target aarch64-unknown-linux-gnu` (Miri interprets other targets;
whether it implements the NEON intrinsics used here is not checked), or a test that
compares each path with the scalar one on the fuzz corpus on an arm64 runner. (2) Replay the fuzz corpora of the decoders under Miri
nightly (the corpus is small; at 3,000× a short corpus is minutes), which joins the two
dynamic tools on the inputs most likely to hit edge cases. Cost: one nightly job.

**Safe claims and do-not-claim.** Safe: "Miri finds UB on the paths the tests execute."
Do not claim Miri proves the absence of UB, or covers code that only runs on large inputs.

**Citation leads.** Tree Borrows (PLDI 2025); Stacked Borrows (POPL 2020); RUDRA;
`cargo-careful`; Kani (bounded model checking for Rust).

**Decision proposed.** adopt — add the nightly corpus replay under Miri; check which SIMD
paths Miri never sees.

## just-2014-mutants

```yaml
title: Are Mutants a Valid Substitute for Real Faults in Software Testing?
authors: René Just, Darioush Jalali, Laura Inozemtseva, Michael D. Ernst, Reid Holmes, Gordon Fraser
year: 2014
venue: FSE 2014, 654-665
doi: 10.1145/2635868.2635929
record: crossref:10.1145/2635868.2635929
fulltext: local copy in the testing corpus (source recorded in docs/research/sota-testing.md)
local: /home/tux/graphlab/papers/testing/2014-just-mutants-real-faults.pdf sha256:264e75e8cc2c62a583b041a4075151549de5b6e95c11cb358147f02d92c6e387
read: full
read_parts: [§1, §2.1-2.6, §3.1-3.3 (Fig. 5, Table 4, Figs 6-9), threats, Table 6]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [petrovic-2022-mutation, zhao-2026-replication]
```

**Problem and contract.** Is a test suite's mutation score a valid proxy for its ability to
detect *real* faults, independently of code coverage? 357 reproducible real faults from 5 Java
programs (Defects4J's origin), developer test pairs (T_pass, T_fail differing by the
fault-triggering test) and 35,141 generated suites (EvoSuite, Randoop, JCrasher) (§2).
Mutants from Major: constant, operator, branch-condition replacement, statement deletion.

**How it works.** RQ1: for each pair, does T_fail kill more mutants than T_pass, controlling
for statement coverage? RQ2: manual analysis of faults with no coupled mutant. RQ3:
point-biserial and rank-biserial correlation between mutation score and real-fault detection;
Wilcoxon and Â12 with coverage controlled (§2.6).

**Results, with their conditions.**
- 73% of real faults are coupled to at least one mutant (§3.1). Mutation score rose for 362 of
  480 pairs (75%); for the 258 pairs where coverage did not rise, it rose for 153 (59%).
  When coverage did not rise, a triggering test killed 2 more mutants on average; 40% killed
  none (Fig. 5).
- Coupled mutants came mostly from conditional-operator replacement, relational-operator
  replacement and statement deletion (§3.1).
- 27% not coupled: 10% would need stronger or new operators; 17% cannot be coupled to any
  mutant - algorithm modification (37 of 63), code deletion (7), similar method called (5),
  numerical overflow/underflow/NaN (4), context sensitivity (4), contract violations (3)
  (Table 4, §3.2).
- Mutation score correlates positively with real-fault detection, more strongly than statement
  coverage; with coverage controlled the effect size stays large for 4 of 5 programs
  (all but Closure) (Figs 8-9, §3.3).

**Limits.** Authors: 5 well-tested Java programs; faults linked through issue trackers; no
class-level operators. Mine: the faults are those already *fixed by developers and
reproducible by a test*, so the fault population excludes bugs nobody found; correlation is
over generated suites; size of suites was not the control variable (Inozemtseva/Papadakis
later showed size confounds; see zhao-2026-replication).

**Takeaways for Everygraph.**
1. *What a mutation score tells.* That tests notice small syntactic changes in the covered
   code - mostly in conditions and statements. It tells nothing about the 17% of fault kinds
   with no mutant: wrong algorithm, overflow, NaN, wrong-but-similar call. In a graph engine
   those are the expensive ones (wrong tie-break rule, i64 weight overflow in Leiden,
   non-associative float sum). The CI comment in `.github/workflows/mutants.yml` ("never an
   argument that the code is correct") is right; keep it.
2. *Operator choice.* cargo-mutants replaces function bodies with default values and swaps
   binary operators (comparison, boolean, arithmetic) - roughly ROR/LCR plus statement-level
   deletion, the productive classes here (from my knowledge of the tool; not re-checked in
   this pass). No change.
3. *Close the gap with seeded algorithmic faults.* `toy.rs`'s six bugs are the "algorithm"
   class the mutants miss (chunk off-by-one, thread-dependent sum, offset overflow, loop
   convention). Add seeded faults of the uncoupled kinds to real kernels behind a test-only
   feature: overflow in a weight sum, NaN propagation in PageRank, "similar method" (out- vs
   in-adjacency). Where: `crates/everygraph-oracle` seeded-bug suite. Each must be caught by
   ≥ 1 m3-16 relation or reference.
4. Cheapest falsifiable test: run cargo-mutants on `crates/everygraph-kernels` with only the
   oracle's tests; list surviving mutants; check whether any m3-16 relation would kill them.

**Safe claims and do-not-claim.** Safe: "73% of 357 real Java faults were coupled to simple
mutants; 17% could not be". Do not claim a mutation score bounds the residual bug count, or
that a high score shows algorithmic correctness.

**Citation leads.** Papadakis et al., "Are mutation scores correlated with real fault
detection?" (ICSE 2018); Inozemtseva & Holmes, "Coverage is not strongly correlated with test
suite effectiveness" (ICSE 2014); Laurent et al. on mutants and real faults (2022, verify);
Defects4J.

**Decision proposed.** adopt as the interpretation rule for cargo-mutants results; experiment
with seeded uncoupled-class faults.

## kalibera-2012-effectsize

```yaml
title: Quantifying performance changes with effect size confidence intervals
authors: Tomas Kalibera, Richard Jones
year: 2012
venue: Technical Report 4-12, School of Computing, University of Kent (June 2012); posted as arXiv 2007.10899 (2020)
arxiv: 2007.10899
record: arxiv:2007.10899
fulltext: https://arxiv.org/abs/2007.10899 (v1); also https://www.cs.kent.ac.uk/pubs/2012/3233/content.pdf (not fetched)
local: /home/tux/graphlab/papers/r7-trust/2012-kalibera-effectsize.pdf sha256:5f3e5519a1bccb21f6da49a88902443ff4d7326eda056537e283146c96eca329
read: full
read_parts: [all of §1–9 read (round 2, 2026-11-30: §2.1–2.2, §3–6, §8.2, §8.4–8.6, §9 added); §7.1 and §7.4–7.6 proofs and derivations skimmed, not checked line by line]
retrieved: 2026-11-30
area: r7-trust
cites: [georges-2007-rigorous]
cited_by: [kalibera-2013-rigorous, laaber-2019-microbenchmarking]
```

**Problem and contract.** Give a performance change as an effect size with a CI ("A is
faster than B by 5.5% +- 2.5%, 95% confidence") instead of a yes/no test. Ratio of mean
times; random-effects model with n levels (build, execution, iteration). Survey: 65 of 122
papers (ASPLOS, ISMM, PLDI, TACO, TOPLAS, 2011) quantified a change by a time ratio.

**How it works.**
- § 7.2.1/7.3.1: hierarchical percentile bootstrap. Resample with replacement at every
  level ("RRR"); this "seems to work best" and is the default (§ 8.3.3 summary).
- § 7.3.2: asymptotic interval from Fieller's theorem on the top-level means.
- A change is declared only if the CI lies entirely outside [1 - t, 1 + t] for a threshold
  t of practical interest; "false alarm" = that happens when both systems are identical
  (§ 8.3, e.g. "lower bound of the interval was above 1.02").
- § 8: false alarm rates and coverage measured by resampling large real data sets (Mono
  .NET; FFT, Rijndael, TCP ping, HTTP benchmarks, 10 tests).

**Results, with their conditions.**
- § 8.3.1, Fig. 3: a non-zero threshold cuts the cost sharply: "For a threshold of 2%, we
  can reach a 2% false alarm rate with only 3 binaries"; with 1% threshold and 2 binaries
  non-FFT benchmarks give up to 1% false alarms.
- § 8.3.2, Fig. 4: ignoring the build level (one binary) makes false alarms grow with
  more executions: "nearly 60% for 100 executions" at threshold 0 (FFT NA OPT); a flat
  experiment gives about 95%; FFT needs a threshold of nearly 9% for 5% false alarms.
- § 8.4.1: asymptotic coverage about 99% at 3 binaries, 95-96% at 50; bootstrap coverage
  differs by benchmark; "the repetition count at the highest level is most important for
  coverage".

**Limits.** One managed runtime (Mono, 2011); ratio of means, not medians; tests and
data from the authors' lab; arXiv copy is the 2012 report, not peer reviewed.

**Takeaways for Everygraph.**
1. The key fact for our gate: if a level that varies is left out of the resampling, more
   repetitions make the CI narrower and the false alarm rate higher, not lower. Our
   across-run `compare` resamples only process repetitions inside each run
   (crates/everygraph-bench/src/harness/compare.rs, `ratio_interval` in stats.rs); the
   run is a level (our own A/A: 13 of 68 cases moved >= 2% between two idle runs).
   Use within-run interleaved A/B for the gate, or resample at the run level as well.
2. Decision rule: Kalibera-Jones alarm only when the CI is wholly outside 1 +- t. Our gate
   fails when the CI is not wholly inside 1 +- delta - an equivalence rule. Under no change
   it fires whenever noise widens the CI past delta. Proposal: three verdicts - regression
   (low > 1 + delta), within (CI inside), inconclusive (else: add rounds).
3. Cheapest test: simulate our rule and theirs on the two existing A/A result files by
   resampling (no machine time); count alarms per 68 cases.

**Safe claims and do-not-claim.** Safe: "ignoring a varying level inflates false alarms
with more repetitions (Kalibera-Jones TR 2012, § 8.3.2)". Do not quote the 60%/95% numbers
as general: they are FFT on Mono with strong build-level variance.

**Citation leads.** Fieller 1954; Davison-Hinkley 1997; Ren et al. 2010 (nested
bootstrap); von Luxburg-Franz 2009 (ratio CIs); the preliminary version at the "Third European Performance Engineering Workshop" (year not checked).

**Decision proposed.** adopt: the CI-outside-threshold alarm rule and run-level awareness.

**Round 2 (2026-11-30), full read.** Nothing read in §3–6 or §8.4–9 changes the card.
Additions: §6.1 gives the optimal repetition counts per level from pilot variances and
repetition costs (n_i = ceil(sqrt(c_{i-1} T_i^2 / (c_i T_{i+1}^2)))); §8.5 shows the
multi-level design halves the interval width against one measurement per build at equal
time (Table VIII). §8.6: "choosing a non-zero threshold for comparisons ... reduces the
necessary experimentation time ... and/or the false alarm rate". The "nearly 60%" of §8.3.2
is the case where a varying level (the build) is ignored: the same mechanism as our
across-run compare, which ignores the run level. Data: Mono 1.1.13 on a Pentium 4.

## kalibera-2013-rigorous

```yaml
title: Rigorous benchmarking in reasonable time
authors: Tomas Kalibera, Richard Jones
year: 2013
venue: ISMM '13 (International Symposium on Memory Management), pp. 63-74
doi: 10.1145/2464157.2464160
record: crossref:10.1145/2464157.2464160 (s2:c4c780508a99d4b8307d49774201d16c875bd62a)
fulltext: https://kar.kent.ac.uk/33611/ (Kent Academic Repository author copy)
local: /home/tux/graphlab/papers/measurement/2013-kalibera-rigorous-benchmarking.pdf sha256:b50fb85079cbaea9524eb202393a60807dd3fc270d91eb80de5dba0faf02dbab
read: full
read_parts: [§1-11 text; Tables 3, 6, 7 described in text; Fig. 1-2; equations of § 9-10 partly garbled in the text extract]
retrieved: 2026-11-30
area: r7-trust
cites: [georges-2007-rigorous, mytkowicz-2009-wrongdata, curtsinger-2013-stabilizer, kalibera-2012-effectsize]
cited_by: [barrett-2017-warmup, laaber-2019-microbenchmarking, bulej-2020-duet]
```

**Problem and contract.** How to repeat benchmarks so that a CI of the result (and of a
ratio of two systems) is honest, at the least cost. Model: an experiment has levels
(build -> process execution -> in-process iteration); each level may add random variation.

**How it works.**
- § 3: "repetition must be done at the highest level that has random variation to avoid
  bias"; lower levels may be repeated only to save time.
- § 6: check independence of iterations once per benchmark/VM/platform by run-sequence,
  lag and ACF plots against a shuffled copy (Fig. 1). Automatic warm-up heuristics (DaCapo
  harness, Georges) err; choosing other iterations changes results "by tens of percent".
- § 8: layout as a build-level factor, via a patched gcc that shuffles function and module
  order (with LTO).
- § 9: a dimensioning experiment estimates variance per level (unbiased estimators T_i^2)
  and gives optimal counts for all but the top level; the top level is added until the CI
  is narrow enough. CI with t on (r_n - 1) degrees of freedom of the top level only.
- § 10: CI of the ratio of means by Fieller's theorem. For similar systems the ratio CI
  half-width is about sqrt(2) times the single-system relative half-width.

**Results, with their conditions.** DaCapo 9.12/2006 on OpenJDK 7 and Jikes RVM, SPEC
CPU2006 with gcc; platforms P1-P5 (hardware table not checked here).
- Survey: 90 papers measured time, 65 gave ratios, 3 tried a CI for the ratio (§ 10).
- Layout, SPEC CPU reference sizes, 30 randomised builds on P3 (§ 8, Fig. 2): variation
  1.7% (xalancbmk), 1.6% (mcf), below 1% for the rest; randomised layouts were
  consistently slower by 3.3% (xalancbmk) and 6.8% (mcf). Training sizes with random link
  order: xalancbmk 4% vs 1%, libquantum 1.9% vs 0.3%.
- DaCapo: variation over 30 binaries larger than over executions for 8 of 24 benchmarks,
  by at most one point except antlr6 (9% vs 3%).
- Tables 6-7: "We do not show counts of fewer than 5 executions" - 5 at the top level is
  their floor for a variance estimate.

**Limits.** JVM-centred; normal-theory intervals at the top level; dimensioning is
expensive (they call it a one-off per system); the layout check is gcc-only. The 6.8%
mcf shift means the default layout was not neutral - a bias, not noise.

**Takeaways for Everygraph.**
1. Our levels: build -> official run (a day, a boot, drive state) -> process repetition
   -> in-kernel iteration. The harness repeats processes. `report --compare` across runs
   treats process repetitions of each run as the whole sample, so run-level variance is
   ignored (the error § 3 warns against). Fix: gate only on within-run interleaved A/B
   (`--compare-by`), or estimate run-level variance from several A/A runs and add it.
   Test: 4 official A/A runs of `headline`; if the between-run variance of case medians is
   above the within-run variance / n, the across-run CI is too narrow.
2. Build level: never randomised. Claims of "no cost" within ~±3% (D4 compressed vs raw)
   need 3-5 builds with different code layouts (Rust: link order or a section shuffle in
   the linker, environment size). Cost: build time; no product risk.
3. Warm-up: a one-time run-sequence check per case (repetition index vs time, shuffled
   copy), not a fixed `warmup = 1` taken on faith (§ 6 recommendation).

**Safe claims and do-not-claim.** Safe: "repeat at the highest level that varies; report
ratio CIs (Kalibera-Jones 2013)". Do not claim they found layout effects negligible in
general: they found them small in variance but up to 6.8% in bias on one platform.

**Citation leads.** Kalibera-Jones TR 4-12 (2012, arXiv 2007.10899); Fieller 1954;
Davison-Hinkley 1997 (bootstrap); Ren et al. 2010 (hierarchical bootstrap); Kalibera-Tuma
2006 (EPEW, earlier counts with biased estimators); Maxwell-Delaney (random effects).

**Decision proposed.** adopt: run-level awareness in the gate and a one-time
independence check per case; experiment: build-level layout randomisation for small-effect
claims.

## kamm-2023-gdbmeter

```yaml
title: Testing Graph Database Engines via Query Partitioning (GDBMeter)
authors: Matteo Kamm, Manuel Rigger, Chengyu Zhang, Zhendong Su
year: 2023
venue: ISSTA 2023, 140-149
doi: 10.1145/3597926.3598044
record: crossref:10.1145/3597926.3598044 (s2:a2a514ed839dafdd0fb76d6c2615f25f35bf8087, openAccess HYBRID, CC BY)
fulltext: none read. Tried: https://dl.acm.org/doi/pdf/10.1145/3597926.3598044 (403 to scripts, although CC BY); https://www.manuelrigger.at/preprints/GDBMeter.pdf (404); https://www.manuelrigger.at/publications/ (no GDBMeter PDF link); arXiv API title search (no hit)
local: none
code: https://github.com/gdbmeter/gdbmeter @ 1a743f762ee852db431d935f24986cb4d693bce9 (licence not checked: GitHub API rate-limited) - README only
read: inaccessible
read_parts: [repository README; Gamera's comparison (zhuang-2023-gamera §6.3)]
retrieved: 2026-11-30
area: r7-trust
cites: [rigger-2020-tlp]
cited_by: [zhuang-2023-gamera]
```

**Problem and contract.** Logic bugs in graph databases (Neo4j, RedisGraph, JanusGraph) found
by porting TLP to graph queries: partition a query's result by a predicate p into p, NOT p,
p IS NULL; the union must equal the unpartitioned result (README; Gamera §2.3).

**How it works (README only).** "Predicate Partitioning" for Cypher and a subset of Gremlin.
The README lists three *less successful* oracles it also implements: Empty Result (an empty
result stays empty if no nodes are added), Non-Empty Result (a non-empty result stays as long
as none of its nodes is removed), Refinement (matching on a subset of the values of a previous
result returns a superset of it). Logs allow replay; reduction is manual.

**Results, with their conditions.** Not read. Second-hand: Gamera reports that GDBMeter
"previously detected a total of 40 bugs on older versions" and, on newer versions in Gamera's
48-h setup, 5 logic bugs, all also found by Gamera (zhuang-2023-gamera §6.3).

**Limits.** Paper unread: no claim about its evaluation can be made here. The README's
ranking of its own oracles (partitioning more successful than empty/non-empty/refinement) is
the authors' statement without numbers.

**Takeaways for Everygraph.**
1. For views and queries, partitioning (TLP) is the relation with the best track record in
   both relational and graph databases (rigger-2020-tlp); refinement-style relations
   ("narrower filter ⇒ subset") were less productive for GDBMeter's authors - build TLP and
   fusion (zhuang-2023-gamera) first, subset relations (jiang-2024-graphgenie) after.
2. Nothing for kernels.

**Safe claims and do-not-claim.** Safe: "GDBMeter ports TLP to graph databases (Kamm et al.
2023)". Do not quote its bug counts from this card (second-hand from Gamera).

**Citation leads.** Missing-paper list: full text at dl.acm.org/doi/pdf/10.1145/3597926.3598044
(CC BY - a browser download is legal); Grand (Zheng et al. ISSTA 2022,
10.1145/3533767.3534409; Semantic Scholar marks it CLOSED, no open copy found).

**Decision proposed.** defer (read the CC BY paper by hand if m7's view tests need its
evaluation); no change to plans.

## khan-2018-rapl

```yaml
title: "RAPL in Action: Experiences in Using RAPL for Power Measurements"
authors: Kashif Nizam Khan, Mikael Hirki, Tapio Niemi, Jukka K. Nurminen, Zhonghong Ou
year: 2018
venue: ACM Transactions on Modeling and Performance Evaluation of Computing Systems (TOMPECS) 3(2), article 9, pp. 1–26
doi: 10.1145/3177754
record: crossref:10.1145/3177754 (doi.org content negotiation); s2:2d5692a9bb894ab34732bc71cfa82e967f3e1502
fulltext: none obtained
local: none
read: inaccessible
read_parts: []
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [dauner-2026-sampling]
```

**Access.** Unpaywall and Semantic Scholar list one green copy: http://hdl.handle.net/10138/321707
(University of Helsinki, HELDA). Tried:
- https://hdl.handle.net/10138/321707 → https://helda.helsinki.fi/handle/10138/321707: Anubis
  anti-bot page ("Making sure you're not a bot!"), curl and WebFetch both. Not bypassed.
- https://dl.acm.org/doi/pdf/10.1145/3177754: HTTP 403.
- https://paperity.org/p/376814695/rapl-in-action-experiences-in-using-rapl-for-power-measurements:
  HTTP 403, Cloudflare challenge.
- https://research.aalto.fi/en/publications/rapl-in-action-experiences-in-using-rapl-for-power-measurements/:
  record page only, links to the DOI and the HELDA handle.
- https://aaltodoc.aalto.fi/items/ed63c859-58f1-4e4e-84fb-162948c0e2dc (Khan's thesis, which
  may reprint the article): anti-bot page. Not bypassed.
- Semantic Scholar abstract field: elided by the publisher.
The owner can open the HELDA copy in a browser.

**What is known without reading it (secondary, do not cite as read).** Intel CPUs only
(Haswell, Skylake per secondary sources), external meters, microbenchmarks plus Stream,
Stress-ng, ParFullCMS; Taito cluster data and EC2. It predates AMD RAPL validation, so it
cannot answer the Zen 4 question.

**Takeaways for Everygraph.** None that rest on this work. Its role for m9-17 is already
covered by schone-2021-zen2 (AMD) and raffin-2024-rapl-software (reading mechanisms).

**Safe claims and do-not-claim.** Cite only as "an Intel RAPL validation"; quote no number.

**Citation leads.** Hackenberg et al. 2015 (Haswell RAPL); Desrochers et al. 2016 (DRAM RAPL).

**Decision proposed.** defer (inaccessible; not needed for the AMD question).

## klees-2018-fuzzing

```yaml
title: Evaluating Fuzz Testing
authors: George Klees, Andrew Ruef, Benji Cooper, Shiyi Wei, Michael Hicks
year: 2018
venue: CCS 2018, 2123-2138
doi: 10.1145/3243734.3243804
record: crossref:10.1145/3243734.3243804 (arxiv:1808.09700)
fulltext: https://arxiv.org/abs/1808.09700 (v2; local copy from the earlier review)
local: /home/tux/graphlab/papers/testing/2018-klees-evaluating-fuzz.pdf sha256:c81da4dfe2bf814e3121097f87ad478f5fde2d38bf44d4966fe882f53cef0acb
read: partial
read_parts: [abstract, §1, §3 (survey, Table 1 legend), §4 (statistics, Figs 2-3), §7 (ground truth, cxxfilt), §9 conclusions; §5-6, §8 skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [ba-2024-dqp]
```

**Problem and contract.** What experimental setup makes a claim "fuzzer A beats fuzzer B"
trustworthy? Survey of 32 fuzzing papers, plus experiments with AFL 2.43b vs AFLFast on nm,
objdump, cxxfilt, gif2png, FFmpeg; 24 h per trial, mostly 30 trials per configuration (§3).

**How it works.** Re-runs the common setups and shows how each shortcut changes the
conclusion: single runs, no statistical test, short timeouts, one seed choice, "unique
crashes" instead of bugs, hand-picked targets.

**Results, with their conditions.**
- Every one of the 32 evaluations lacked something (§1, §9).
- Variance: on nm one AFL run found ~1,200 crashing inputs and one AFLFast run ~800, while the
  medians of 30 runs were ~400 vs ~1,250 (§1). Mann-Whitney U and Â12 recommended (§4).
- Timeouts: with an empty seed, AFL had 0 crashes on gif2png at 13 h vs ~40 for AFLFast; at
  24 h 39 vs 52 (§1).
- Seeds: AFLFast found > 1,000 crashes on nm from an empty seed, 24 from a small non-empty
  seed (§1).
- Ground truth on cxxfilt: 57,142 "unique" crashes by AFL coverage profile were fixed by 9
  patches; stack hashes over-count (~46 per bug) and wrongly merge 16% of hashes; in 5 cases
  de-duplication would have hidden a bug (§1, §7).
- Recommendations: multiple trials and a test; ground-truth bug counts; several seeds;
  ≥ 24 h; a diverse benchmark with known bugs (§9).

**Limits.** Two fuzzers, five programs, one ground-truth study (cxxfilt); the authors say the
benchmark question is open. Recommendations are for *comparisons*, not for regression gates.

**Takeaways for Everygraph.**
1. *What fuzzing results can claim (decision 4).* Our CI fuzzing (`ci.yml` replay and 5-min PR
   runs, `fuzz.yml` 1 h nightly per target) can claim only: "these inputs and their
   descendants did not crash or trip an assertion in this time". It cannot claim absence of
   bugs, coverage of the format, or that one target/strategy is better than another. The
   header of `fuzz.yml` already says this. Keep that wording in release notes and SECURITY.md.
2. *Count bugs, not crashes.* If a nightly run reports many crashes, group by the fix that
   removes them (as §7 did), never by stack hash alone.
3. *Canaries are still missing.* To know the nightly run can find anything, keep 2-3 canary
   bugs behind a test-only cfg (a re-introduced codec off-by-one; a declared-length
   pre-allocation in a reader) and measure time-to-detect over ≥ 10 nightly trials; report the
   median and range, not one run. Where: `tools/fuzz.sh`, a weekly job. Cost: CI minutes on
   free runners; ~1 h per canary per trial.
4. *Any comparison we publish* (e.g. "structure-aware target finds X faster") needs ≥ 10-30
   trials, a Mann-Whitney test and canaries as ground truth. Otherwise do not publish it.

**Safe claims and do-not-claim.** Safe: "single fuzzing runs and crash de-duplication
heuristics can reverse conclusions (Klees et al. 2018)". Do not say "fuzzed for N hours
without crashes" implies robustness, or that 57,142:9 is a typical ratio.

**Citation leads.** Magma (Hazimeh et al. 2020) and FuzzBench (Metzman et al. 2021) as ground
truth benchmarks (from memory, verify); Böhme et al. on fuzzing as statistical estimation
(residual risk; verify); Schloegel et al. 2024 "SoK: Prudent evaluation practices for fuzzing"
(S&P 2024, from memory, verify) - a newer re-check of Klees' rules.

**Decision proposed.** adopt (claim wording, canaries with time-to-detect); reject publishing
fuzzer comparisons without the full protocol.

## krause-2025-detjet

```yaml
title: Deterministic Parallel High-Quality Hypergraph Partitioning
authors: Robert Krause, Lars Gottesbüren, Nikolai Maas
year: 2025
venue: 2025 Proceedings of the Conference on Applied and Computational Discrete Algorithms (ACDA), 222–236
doi: 10.1137/1.9781611979084.17 (Crossref also returns 10.1137/1.9781611978759.17 with the same metadata)
record: crossref:10.1137/1.9781611979084.17 ; arxiv:2504.12013
fulltext: https://arxiv.org/abs/2504.12013 (v2, 12 May 2025)
local: /home/tux/graphlab/papers/kernels/2025-gottesburen-detjet.pdf sha256:dfc1e18f636396b04297a8787d036aefc55fc9d9e0eac3ae1066e557e942c538
code: https://github.com/kahypar/mt-kahypar/tree/rk-nm/new-deterministic (not read)
read: partial
read_parts: [abstract, §1, §6 (deterministic coarsening: prefix doubling, swap prevention), §7.1 setup, §7.2 (deterministic coarsening, re-read 2026-11-30 round 2), §7.3–7.5 text, Table 1, Appendix B; §2–5 (Jet, flows) skimmed. r3-communities read the whole paper (its card krause-2025-detjet, read: full)]
retrieved: 2026-11-30
area: r7-trust
cites: [gottesburen-2022-deterministic]
cited_by: []
```

**Why this work (extra lead from the area lead).** Follow-up of gottesburen-2022-
deterministic; it closes most of the det/non-det gap in a local-moving pipeline, which is
our question (2).

**Problem and contract.** Deterministic multilevel hypergraph and graph partitioning
with the quality of the non-deterministic default; same result for any thread count.

**How it works (the parts relevant to us).**
- Prefix-doubling sub-rounds in coarsening (§6): start with one vertex per sub-round for
  100 sub-rounds (sequential), then double the sub-round size each time, up to 1% of the
  vertices. Reason: in the first synchronous sub-round all clusters are singletons, while
  asynchronous code lets early merges inform later moves.
- Swap prevention (§6): if u wants v's cluster and v wants u's in one sub-round, keep
  one as target (heavier cluster wins). Everygraph already has a rule for singletons
  ("two singletons never swap", level.rs).
- Jet refinement (§4): a refinement whose rounds are naturally synchronous, with a
  deterministic rebalancer; deterministic flows on top of a non-deterministic max-flow,
  because the resulting bipartition is unique (§5).

**Results, with their conditions.** AMD EPYC 9684X (one socket, 96 cores), 64 threads;
94 hypergraphs + 38 irregular + 33 regular graphs; k ∈ {2, 8, 11, 16, 27, 64, 128},
ε = 0.03, 5 seeds.
- DetJet matches the quality of non-deterministic Mt-KaHyPar-Default and is 15% slower
  in the geometric mean, with a few hypergraph outliers ≥ 4× (§7.5, Table 1). **This
  ratio compares two different refinement algorithms** (DetJet's Jet refinement against
  the default's parallel FM) over the whole partitioner; it is not the price of
  determinism for one algorithm.
- The like-for-like number is the coarsening, a synchronous clustering by local moving
  (the step closest to Leiden's local moving): the earlier and the improved deterministic
  coarsening are **16% and 24% slower** than the non-deterministic coarsening in the
  geometric mean, "due to overheads incurred by the approval step and more frequently
  synchronizing threads" (§7.2). Coarsening is a minority of the total time (App. C).
- Sub-rounds: prefix doubling runs 100 one-vertex sub-rounds, then doubles the sub-round
  size up to 1% of the vertices, so a coarsening pass has about 200 sub-rounds (§6) —
  more than our 64–128, not fewer. The earlier schedule used r = 3 random sub-rounds.
- Over the earlier deterministic mode (SDet): 1.18× better quality (1.42× on irregular
  graphs). Self-relative speedup of Jet: 22.5× average, 55× max on 64 cores, about 12×
  at 16 cores (§7.4, on an EPYC 7702P).
- Appendix B: prefix doubling alone gives no final-quality gain (refinement compensates);
  swap prevention and a rating-function bug fix do.

**Limits.** Partitioning objective (connectivity, cut), not modularity; the 15% is a
whole-pipeline ratio; Jet is a refinement algorithm without an analogue in Leiden.

**Takeaways for Everygraph.** (Corrected 2026-11-30, round 2, after r3-communities §2.5.)
1. Like-for-like, deterministic synchronous clustering costs 1.16–1.24× its asynchronous
   twin at 64 cores, with about 200 sub-rounds per pass. So the price of determinism in a
   local-moving step can be near 1.2×; our 2.4–3.0× for Leiden is not a law. The 1.15×
   whole-pipeline figure must not be cited as that price.
2. Their cost is per-sub-round overhead (approval step, synchronization), not the number
   of sub-rounds as such: they use more sub-rounds than we do. Fewer sub-rounds raised our
   own work 1.4–2.3× (lab m1-04, as r3 reports). So E1 must profile the phases of a
   sub-round (decide, barrier wait, commit) and add swap prevention as an arm, rather than
   cut the number of sub-rounds.
3. Fixing correctness bugs moved quality more than schedule tricks (their App. B):
   compare det and fast Leiden decisions on small graphs for unexplained differences.

**Safe claims and do-not-claim.** Safe: "deterministic synchronous clustering in
Mt-KaHyPar costs 16–24% more time than its non-deterministic version at 64 cores
(Krause et al. 2025, §7.2)". Do not cite the 1.15× as a price of determinism (it compares
two refinement algorithms); do not transfer either ratio to Leiden without measuring.

**Citation leads.** Gilbert et al. Jet (their [21]); Maas et al. graph benchmark sets
([40]); KaMinPar; Picard–Queyranne (unique min cuts).

**Decision proposed.** experiment: a phase profile of a deterministic sub-round and swap prevention, inside r3's E1; prefix doubling only as a secondary arm.

## laaber-2019-microbenchmarking

```yaml
title: Software microbenchmarking in the cloud. How bad is it really?
authors: Christoph Laaber, Joel Scheuner, Philipp Leitner
year: 2019
venue: Empirical Software Engineering 24(4), pp. 2469-2508
doi: 10.1007/s10664-019-09681-1
record: crossref:10.1007/s10664-019-09681-1 (s2:5ad6b2439fc13afcc78e9e2bde8d4f557c6c722c)
fulltext: author post-print (the PDF says "post-peer-review, pre-copyedit version"); open preprint also at doi.org/10.7287/peerj.preprints.3507v1 (per S2)
local: /home/tux/graphlab/papers/measurement/2019-laaber-microbenchmarking-cloud.pdf sha256:57b57c4eb128cb9db9ce30483d2ecc48b77338fa269770c884e9028c8e9d0724
read: full
read_parts: [abstract, §1, §2, §3, §4 (prose; Table 5 per-benchmark values not checked one by one), §5.1–5.4, §6.1–6.3, §7, §8; online appendix not read]
retrieved: 2026-11-30
area: r7-trust
cites: [abedi-2017-rmit, kalibera-2012-effectsize, kalibera-2013-rigorous, georges-2007-rigorous, mytkowicz-2009-wrongdata]
cited_by: [bulej-2020-duet, daly-2020-changepoint, traini-2023-steadystate]
```

**Problem and contract.** Can microbenchmarks detect slowdowns when run on public clouds?
19 Java (JMH) and Go benchmarks from 4 projects, AWS/GCE/Azure (3 instance types each) and
one IBM Bluemix bare-metal server; > 4.5 M data points; 10 trials per instance on 50
instances. Two tests: Wilcoxon rank-sum (with effect size) and overlap of bootstrapped CIs.

**How it works.** A/A tests: 100 random draws of test and control groups from the same
data; a benchmark-environment pair is "too unreliable" above 5% false positives (FPs),
Bonferroni-corrected over the 100. Two sampling strategies: instance-based (different
instances for A and B) and trial-based (A and B on the same instances, trials in random
order - RMIT). CIs use a hierarchical bootstrap at instance, trial and iteration level
"similar to Kalibera and Jones" with 100 bootstrap iterations (a stated cost compromise).
Minimal detectable slowdown (MDS) by injecting known slowdowns into one group.

**Results, with their conditions.**
- CoV ranges from 0.03% to > 100% across benchmarks and instance types (abstract).
- Table 6 (bleve-3, overlapping-CI test): 1 instance x 1 trial gives about 40% FPs even on
  the Bluemix bare-metal server; same-instance (trial-based) sampling with 3 instances x 5
  trials brings all but one cloud environment to 0%.
- § 5.3.2, Fig. 7: with 1 instance x 1 trial only 18/190 (Wilcoxon) and 8/190 (CI)
  configurations stay below 5% FPs; with 5 instances x 5 trials trial-based, 185/190 and
  189/190 do. Overall 75 (0.4%) and 106 (0.6%) FPs in 19,000 simulated tests at that size.
- § 6.1.3: to find slowdowns of 10% or less, "20 instances with five trials each"; some
  benchmarks (log4j2-5) never detect realistic slowdowns.

**Limits.** Microbenchmarks of ms scale, not multi-second multithreaded kernels; 100
bootstrap iterations; 2017-2018 clouds; no bare-metal machine under the authors' control.

**Takeaways for Everygraph.**
1. Correction to sota-measurement.md § 2/§ 3.1: Laaber § 6.1.3 does not propose a per-case
   threshold calibrated from one A/A run. It says to always run A/A tests to validate a
   setup, to keep FPs <= 5% over 100 draws, and to tune repetitions per benchmark. Our
   `--write-deltas` (one A/A comparison sets delta = the observed interval extent) is our
   own design, not Laaber's.
2. What to copy: measure the gate's FP rate and its minimal detectable slowdown, per case,
   by resampling A/A data and by seeded slowdowns (Laaber's MDS). Where: a
   `bench`-crate test or a `report --calibrate` mode; issue m3-12. Cost: compute only once
   A/A rows exist. Falsifiable: on 2 x 6 A/A repetitions of headline, does any case exceed
   5% FPs at our delta?
3. Same-host randomized trials are the strong design (their trial-based sampling = our
   `run --interleave` with both binaries in one run).

**Safe claims and do-not-claim.** Safe: "same-instance randomized trials with 5 x 5 samples
kept A/A false positives below 5% for 185-189 of 190 configurations (Laaber et al. 2019,
Fig. 7)". Do not say Laaber recommends a 1-run A/A calibration of thresholds.

**Citation leads.** Laaber et al. 2020 on dynamic reconfiguration of microbenchmarks
(cited by Traini; venue not checked); Bulej et al. 2017 (Unit testing performance with stochastic performance
logic); Leitner-Bezemer 2017 (ICPE, Java microbenchmark practice); Ren et al. 2010.

**Decision proposed.** adopt the A/A-FP and seeded-slowdown validation; correct the
attribution in our docs.

**Round 2 (2026-11-30), full read.** §5.1–5.4 and §6 confirm the card: A/A tests use
100 random test/control draws per configuration and call a configuration unreliable above
5% false positives (§5.3); trial-based sampling (test and control on the same instances,
"ideally in randomized order") "leads to substantially better slowdown detection" (§6.1.2);
with 20 instances and trial-based sampling, a slowdown below 10% is reliably detectable in
77–83% of configurations (§8). §5.1.2: their bootstrap is Kalibera–Jones' hierarchical one
(instance, trial, iteration levels), 100 iterations per interval. §6.1.3 gives no general
rule for repetition counts and asks tool chains to track variability per benchmark. These
support paired rounds in one run and per-case validation on held-out A/A draws.

## ladisa-2023-supply-chain

```yaml
title: "SoK: Taxonomy of Attacks on Open-Source Software Supply Chains"
authors: Piergiorgio Ladisa, Henrik Plate, Matias Martinez, Olivier Barais
year: 2023
venue: IEEE S&P 2023
doi: 10.1109/SP46215.2023.10179304
arxiv: 2204.04008
record: arxiv:2204.04008 (v2)
fulltext: https://arxiv.org/pdf/2204.04008
local: /home/tux/graphlab/papers/r7-trust/2023-ladisa-sok-supply-chain.pdf sha256:d7860eb239914621d49c69f6cac2c76fbdc97777ec65fcc8fd64434678a45033
read: partial
read_parts: [abstract, §I–III (method), §IV taxonomy overview, §V safeguards and the expert/developer surveys (Table I discussion), §VI ecosystems]
retrieved: 2026-11-30
area: r7-trust
cites: [ohm-2020-backstabber, lamb-2022-reproducible]
cited_by: []
```

**Problem and contract.** How do attackers get malicious code into open-source artefacts
that others run, and which safeguards address which vectors at what cost?

**How it works.** A literature review plus 94 real incidents give an attack tree of 107
vectors (contributions, VCS, build, distribution, dependency resolution, accounts), mapped
to 33 safeguards. 17 experts rated utility and cost; 134 developers reported awareness and
use.

**Results, with their conditions.** Best utility-to-cost (expert ratings): protect the
production branch, remove unused dependencies, version pinning (§ V-B). Worst: build
dependencies from sources. Merge-request review had the highest mean utility (4.6).
Reproducible builds: utility 5 from 10 of 17 experts, cost 4–5 from 12 of 17. The three
safeguards developers use most: removing unused dependencies, version pinning,
vulnerability scanners in CI. Cargo and Go were not hit by dependency confusion; Maven,
npm, pip, NuGet and Composer were (§ VI).

**Limits.** Ratings are opinions of small samples; no measured incident reduction.

**Takeaways for Everygraph.** Our state (checked 2026-11-30): pinning **level**
(`Cargo.lock` with `--locked`; every action pinned by SHA); scanner **level** (`cargo deny`
with RustSec advisories); bans and licences **ahead** of most projects (`deny.toml`).
Gaps, cheapest first:
1. **Unused dependencies**: no check in CI. `cargo machete` (fast, heuristic) or
   `cargo udeps` (nightly, exact) in the weekly job. Cost: one job; risk: false positives
   from macros.
2. **Branch protection and required review on `main`** is an owner setting (GitHub). It
   needs the owner's hands; the agents commit through pull requests already.
3. **Build-time code**: 216 third-party packages; 50 have build scripts and 13 are
   procedural macros (`cargo metadata --offline`, all features, 2026-11-30). They run on
   every developer machine and CI runner. Audits (cargo-vet with imported audits from
   Mozilla, Google and others) cover the most-used crates cheaply; a full audit is not
   proportionate for one maintainer.
4. Reproducible builds: high utility, high cost; for wheels and binaries only after 0.1.

**Safe claims and do-not-claim.** Safe: "experts rated pinning, pruning unused
dependencies and branch protection as the cheapest useful safeguards." Do not present the
ratings as measured effectiveness.

**Citation leads.** Ohm et al. 2020; SLSA framework; Zimmermann et al. USENIX Security 2019
(npm); Vu et al. (lastpymile, 2021); cargo-vet docs; Sigstore (CCS 2022); OpenSSF Scorecard.

**Decision proposed.** adopt 1 now; ask the owner for 2; defer 3–4 to the release plan.

## lamb-2022-reproducible

```yaml
title: "Reproducible Builds: Increasing the Integrity of Software Supply Chains"
authors: Chris Lamb, Stefano Zacchiroli
year: 2022
venue: IEEE Software 39(2)
doi: 10.1109/MS.2021.3073045
arxiv: 2104.06020
record: arxiv:2104.06020
fulltext: https://arxiv.org/pdf/2104.06020
local: /home/tux/graphlab/papers/r7-trust/2022-lamb-reproducible-builds.pdf sha256:eb185aea7b52f91376ae67c05be36e2f3910398bba95cfdb16857e383c175dc0
read: full
read_parts: [all (short magazine article)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [ladisa-2023-supply-chain]
```

**Problem and contract.** A user can review source but runs binaries. A build is
reproducible when anyone can rebuild bit-for-bit identical artefacts from the same source,
environment and instructions (Definition 1), so independent rebuilders can vouch for a
binary.

**How it works.** Remove sources of variation: timestamps (`SOURCE_DATE_EPOCH`), build
paths, file order, locale, hash-map iteration order (Listing 3), uninitialized memory;
record the build environment; compare with independent rebuilds.

**Results, with their conditions.** Debian, the project's main case, reached over 95% of
its 30,000+ source packages reproducible in its test framework (text, about seven years of
work).

**Limits.** Experience report; reproducibility does not prove the source is benign.

**Takeaways for Everygraph.** Our determinism rules (fixed hashers, no clock in results,
sorted outputs) are the same discipline for results; extending it to artefacts is cheap
for Rust binaries and wheels: build twice in CI in different paths and compare hashes
(with `--remap-path-prefix` and `SOURCE_DATE_EPOCH`). Where: the release workflow (m8),
before the first binary release. Cost: one CI job; risk: non-reproducible inputs from
build scripts (see ladisa-2023-supply-chain). Cheapest test: build `everygraph-cli` twice
in two directories on one runner and diff the binaries.

**Safe claims and do-not-claim.** Safe: "reproducible builds let third parties verify
that a binary matches its source." Do not claim they prevent a malicious source change.

**Citation leads.** Thompson "Reflections on trusting trust" (1984); Wheeler diverse
double-compiling (2005); reproducible-builds.org; Sigstore.

**Decision proposed.** defer to the first binary release; then adopt the double-build check.

## leblanc-2023-chipmunk

```yaml
title: "Chipmunk: Investigating Crash-Consistency in Persistent-Memory File Systems"
authors: Hayley LeBlanc, Shankara Pailoor, Om Saran K R E, Isil Dillig, James Bornholt, Vijay Chidambaram
year: 2023
venue: EuroSys 2023
doi: 10.1145/3552326.3567498
record: crossref:10.1145/3552326.3567498
fulltext: author copy taken by the earlier review (papers/testing)
local: /home/tux/graphlab/papers/testing/2023-leblanc-chipmunk.pdf sha256:0dada65d2afc07cf4472751921fd36e6a280105e8e0d027ea0c198b8a4b1160b
read: partial
read_parts: [abstract, §1–2, §3 design (in-flight writes, crash-state construction), §5 observations (Table 2), §5.1.2 subset sizes]
retrieved: 2026-11-30
area: r7-trust
cites: [mohan-2018-crashmonkey]
cited_by: []
```

**Problem and contract.** Find crash-consistency bugs in persistent-memory (PM) file
systems, including crashes in the middle of a system call, with ACE and Syzkaller as
workload generators.

**How it works.** Logs every store, flush and fence to PM (kprobes/uprobes); between two
fences, in-flight writes may persist in any subset; each crash state is the last
persistent state plus a subset of in-flight writes; recovery runs, then an oracle checks
the state and that the file system is still usable.

**Results, with their conditions.** 23 new bugs in five PM file systems (abstract). §5.1.2:
of the 11 bugs needing a crash mid-system-call, **10 appear by replaying a single
in-flight write** onto the last persistent state; the other needs two. So Chipmunk
enumerates subsets in increasing size and caps it (max in-flight seen: 20 writes in some
PMFS calls). Table 2: many bugs are logic/design bugs; **rebuilding volatile state at
recovery** is a frequent source (9 bugs); short workloads suffice.

**Limits.** PM-specific (stores and fences, not blocks); kernel tracing.

**Takeaways for Everygraph.**
1. Our `crash_images` enumerates nothing/everything, prefixes, suffixes, **each write
   alone**, tears, garbage and 12 random subsets per step (`tests/container.rs`
   l. 895–980). Missing relative to Chipmunk: **every pair** of pending writes. A commit
   window has few writes (sections + TOC + set_len), so all pairs cost little. Add them.
2. Recovery-rebuild bugs: our open rebuilds nothing volatile beyond the TOC, so the
   class is small for `.eg`. It will not be small for m2-13 resume (phase state rebuilt
   from the manifest and kept files): test recovery from every crash image of the
   manifest protocol, then crash again.
3. Double crash: `crash_recover_commit_crash` (l. 1145–1167) crashes the second update at
   every step, but takes only two first-crash images (everything written; nothing pending)
   at every second step. Extend to the torn and garbage first-crash images: they leave
   uncommitted bytes past the committed end, which the second commit must overwrite.

**Safe claims and do-not-claim.** Safe: "10 of 11 mid-call PM crash bugs need only one
replayed in-flight write (Chipmunk)". Do not transfer counts to block devices.

**Citation leads.** SquirrelFS (LeBlanc et al. OSDI 2024: typestate for ordering);
Vinter (ATC 2022); Witcher (SOSP 2021); Yat (ATC 2014).

**Decision proposed.** adopt (pairs; wider double-crash images); cost: seconds of test.

## lecuyer-2017-parallelrng

```yaml
title: Random numbers for parallel computers: Requirements and methods, with emphasis on GPUs
authors: Pierre L'Ecuyer, David Munger, Boris Oreshkin, Richard Simard
year: 2017
venue: Mathematics and Computers in Simulation 135, 3–17
doi: 10.1016/j.matcom.2016.05.005
record: openalex:W2416145065 (OA status hybrid, licence CC BY per OpenAlex and Semantic Scholar); HAL hal-01399537
fulltext: owner download, 2026-11-30 (publisher version, CC BY)
local: /home/tux/graphlab/papers/r7-trust/2017-lecuyer-parallelrng.pdf sha256:b3511855ca454ce342c0bae289136c651a7fa4d718af92bc13e14d2fc072596e
code: none
read: full
read_parts: [§1–6 (references skimmed)]
retrieved: 2026-11-30
area: r7-trust
cites: [salmon-2011-philox]
cited_by: []
```

**Problem and contract.** A survey of what parallel simulation needs from random number
generators (many streams, reproducibility, small state) and of the methods and libraries
that provide it, with emphasis on GPUs.

**How it works / Results.**
- Requirements (§ 1): many virtual streams that behave as independent; exact
  reproducibility across machines, thread counts and runs; common random numbers, i.e.
  "the same random numbers are used for the same purpose across configurations".
- Ways to make streams (§ 4): one shared stream (rejected: not reproducible, a
  bottleneck); different parameters per stream (independence must be tested); leapfrog;
  equally spaced blocks of one long sequence (the usual way; test the dependence across
  streams with interleaved vectors in TestU01); random seeds (overlap probability ≈ s²ℓ/ρ);
  and, for counter-based generators, **a different key per stream**: "one can just take
  its ID number (or a bijective function of it) as the key", with the caveat that the
  independence of different keys rests on the cipher assumption and "is not formally
  proved" (§ 4).
- Where to assign streams (§ 4, § 6): **not to threads or processing elements** but to
  tasks and to each use of random numbers in the model; otherwise results depend on how
  work is assigned. A task may need several streams.
- Counter-based generators (§ 3): state = counter, all work in the output function;
  any position can be computed directly; Philox, Threefry and ARS are Crush-resistant
  "and this was a prime criterion in their design"; "there is no theoretical analysis of
  uniformity for their point sets". cuRAND and clRNG ship Philox-4×32-10.
- Dynamic trees of streams (§ 4): when streams must split during the run without a
  central monitor, seeding by hashing is accepted, with collision probability made small.

**Limits.** A survey: no new measurements; GPU-centred.

**Takeaways for Everygraph.**
1. **Confirms the key schema of `rng.rs`.** Our draws are keyed by purpose and entity
   (seed, purpose, entity, level, round, draw), never by thread or worker: exactly the
   assignment §§ 4 and 6 recommend for reproducibility across thread counts. The key is
   `seed XOR (tag · 0x9E37_79B9_7F4A_7C15)` (`crates/everygraph-core/src/rng.rs` l. 146),
   a bijective function of the tag for a fixed seed: the method the paper describes. The
   paper gives no warning against XOR-derived keys; it warns only that key independence
   is an assumption about the cipher.
2. **One residual risk, quantified by the paper's own formula:** two different (seed,
   tag) pairs can give the same 64-bit key. For s keys drawn at random the chance of any
   collision is about s²/2^64 (§ 4): ≈ 2^-24 for a million (seed, purpose) pairs. Not a
   reason to change anything; worth one sentence in `rng.rs`'s schema comment.
3. The paper's test recommendation (TestU01 on interleaved streams) is what Salmon et
   al. ran for Philox (salmon-2011-philox); no new test is needed for us.

**Safe claims and do-not-claim.** Safe: "L'Ecuyer et al. (2017) recommend assigning
streams to tasks and uses, not to threads, and describe per-stream keys of a
counter-based generator as a simple method whose independence is assumed, not proved".
Do not cite it for Philox's statistical quality: cite Salmon et al. 2011.

**Citation leads.** L'Ecuyer et al. RngStreams (2002); clRNG (L'Ecuyer et al.); TestU01
(L'Ecuyer and Simard 2007); Claessen and Pałka 2013 (splittable generators by hashing);
Passerat-Palmbach TaskLocalRandom.

**Decision proposed.** adopt as background — keep Philox and the key schema; add the
collision note to the `rng.rs` comment when that file is next touched.

## leis-2021-costoptimal

```yaml
title: Towards Cost-Optimal Query Processing in the Cloud
authors: Viktor Leis, Maximilian Kuschewski
year: 2021
venue: PVLDB 14(9), pp. 1606–1612 (CC BY-NC-ND 4.0)
doi: 10.14778/3461535.3461549
record: crossref:10.14778/3461535.3461549 (doi.org content negotiation)
fulltext: https://www.vldb.org/pvldb/vol14/p1606-leis.pdf
local: /home/tux/graphlab/papers/r7-trust/2021-leis-costoptimal.pdf sha256:9af76def744a2480ef13336d68cde8d575f90da17076c736a8e284c9ae6212f3
read: full
read_parts: [§1–§5, Table 1, Figs. 2–5]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Problem and contract.** In the cloud the goal is the money cost of a workload under a time
limit, not run time on fixed hardware. A small model gives the cost of an ideal OLAP engine
on each EC2 instance; it is a lower bound, not a model of any real system (§1, §4.5).

**How it works.** Cost = execution time × instance price, with per-second billing (§1, §4.2).
Time is the sum of phases: CPU hours ÷ cores, plus bytes from S3 at 80 % of network speed,
plus DRAM/SSD/S3 levels for cached and materialized data (Zipf skew variables), plus a
network exchange and Amdahl scalability fraction when scaling out (M1–M3, §4). Prices are
on-demand us-east-1, June 2020 (Table 1). Code: github.com/maxi-k/costoptimal-model (not read).

**Results, with their conditions.**
- Worked example: 1 TB scan from S3 on c5n.18xlarge ≈ 100 s ≈ $0.11, against $5 on Athena
  (≈ 50×) (§1).
- Resource prices differ widely between instances: cores per dollar 4.9×, DRAM per dollar
  3.5×, network per dollar 28.5× (§1, Table 1).
- A wrong instance can cost over 4× the optimum for the same workload (Fig. 3).
- The optimum moved over 2015–2020: NVMe instances halved the balanced workload's cost; 100
  Gbit instances cut the network-bound one to a quarter; CPU-bound barely changed (Fig. 2).
- A prototype on 11 instances followed the predicted cost with a near-constant factor (Fig. 5).

**Limits.** Phases are added, not overlapped. One query type validated. Prices and instance
types age fast (their own Fig. 2). It prices whole instances, so memory you reserve but do
not use still costs; it does not use a memory-time metric.

**Takeaways for Everygraph.**
1. m9-17: money cost is a derived column, never the measurement. Store wall time, CPU-seconds,
   peak and integrated memory; compute "$ per run" afterwards from a dated price table
   (instance, region, date) so the table can be redone when prices change.
2. For a single machine, the billed quantity is wall time × whole machine price. So the
   honest cost of a run on a reserved box is machine-seconds; GiB·s matters only where
   memory is shared or billed per GB (serverless, co-scheduled jobs). Report both:
   reserved budget × wall ("reserved GiB·s") and the measured integral ("used GiB·s").
3. Their capacity-per-dollar view fits our capacity curve (m3-12 S9): for each memory
   budget, cost = time × price of the cheapest instance with that RAM. Test: compute this
   for one kernel from existing capacity-curve rows; check whether "small RAM, longer time"
   ever wins.

**Safe claims and do-not-claim.** Safe: "in the cloud the relevant cost is time × price of
the resources held (Leis and Kuschewski 2021)". Do not quote their $ figures as current.

**Citation leads.** Floratu et al. 2011 (TPCTC, "When free is not really free"); Lambada
(Müller et al. SIGMOD 2020); Vuppalapati et al. NSDI 2020 (Snowflake); Bilal et al. PVLDB
2020 (cloud configuration search); Kuschewski et al. follow-ups on cost-optimal engines.

**Decision proposed.** adopt (cost as derived column from a dated price table).

## lemieux-2018-perffuzz

```yaml
title: "PerfFuzz: Automatically Generating Pathological Inputs"
authors: Caroline Lemieux, Rohan Padhye, Koushik Sen, Dawn Song
year: 2018
venue: ISSTA 2018
doi: 10.1145/3213846.3213874
record: crossref:10.1145/3213846.3213874
fulltext: author copy taken by the earlier review (papers/testing)
local: /home/tux/graphlab/papers/testing/2018-lemieux-perffuzz.pdf sha256:d90f72e56ab3c3d45ac8b2e993264f14eb6f945130459f4c2acc70121df99066
read: partial
read_parts: [abstract, §1–3 (wf example, Algorithm, newMax), §4–5.1 (setup, Defs. 7–8, Fig. 3–4), §6 threats skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [petsios-2017-slowfuzz]
cited_by: []
```

**Problem and contract.** Generate inputs that make one part of a program run very
often (hot spots), not just inputs with a long total path. Cost = per-edge execution
counts; deterministic.

**How it works.** AFL extension. Feedback is a map from each CFG edge to its hit count
for one input. Keep a child if it adds coverage **or** sets a new maximum count for
**any** edge (`newMax`, Algorithm 1 line 9). Inputs that hold a current maximum are
favored. A scalar objective (total path length, SlowFuzz) gets stuck in local maxima;
the multi-dimensional one does not (§5.1). §3 notes the same scheme works for other
keys, e.g. bytes allocated per malloc site; not evaluated.

**Results, with their conditions.** libpng, libjpeg-turbo, zlib (decompression driver),
libxml2 (OSS-Fuzz drivers), 6 h, max input 500 bytes, 20 repetitions (§4). Versus
SlowFuzz: max hot spot 5×–69× higher, path length 1.9×–24.7× longer (abstract, §5.1).
Micro-benchmarks (insertion sort, PCRE URL regex, wf) reach known quadratic behaviour.

**Limits.** Small inputs (500 B); single-threaded C; counts are AFL bucketed; no
memory key evaluated.

**Takeaways for Everygraph.**
1. A decompressor is a standard target here (zlib). Our text reader's zstd/gzip path
   should get the same oracle: per-input work counters (bytes decoded, lines, frames)
   with a "new maximum of any counter" retention — cheapest as a libFuzzer custom
   counter or simply an assertion of a ratio bound per counter.
2. For m3-10, PerfFuzz's map-of-maxima maps to "untracked bytes per phase tag"
   (Challenge 3.3); the paper motivates it but did not test memory keys.
3. Deterministic counts make findings reproducible; no wall-clock thresholds in tests.

**Safe claims and do-not-claim.** Safe: "per-edge maxima as fuzzing feedback found 5–69×
hotter spots than SlowFuzz on four C libraries (6 h × 20)". Do not claim it was shown for
memory.

**Citation leads.** SlowFuzz; MemLock; HotFuzz (NDSS 2020); Badger; libFuzzer
`-use_value_profile` and extra counters (`__sancov_cntrs`).

**Decision proposed.** monitor; reuse the map-of-maxima idea in m3-10 and in the text
fuzz target only as a ratio assertion now.

## lipp-2021-platypus

```yaml
title: "PLATYPUS: Software-based Power Side-Channel Attacks on x86"
authors: Moritz Lipp, Andreas Kogler, David Oswald, Michael Schwarz, Catherine Easdon, Claudio Canella, Daniel Gruss
year: 2021
venue: IEEE S&P 2021
doi: 10.1109/SP40001.2021.00063
record: crossref:10.1109/SP40001.2021.00063
fulltext: https://platypusattack.com/platypus.pdf
local: /home/tux/graphlab/papers/r7-trust/2021-lipp-platypus.pdf sha256:c2e066a02f51447938542e6d2170f1b296b01aed5d08908dcbc4ffcac65dfb78
read: partial
read_parts: [abstract, §I, §II-A (RAPL, Table I update intervals), §III threat model, §VI countermeasures]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Problem and contract.** RAPL energy counters, readable without privileges through Linux
powercap, leak data-dependent power: an unprivileged process can distinguish instructions
and operand Hamming weights and recover keys. Disclosed to Intel (CVE-2020-8694/8695) and
AMD (CVE-2020-12912).

**How it works.** Repeated reads of package/core energy at the counters' update rate
(Table I: 50 µs for PP0 energy read directly; 1 ms documented), averaged over many runs.

**Results, with their conditions.** Attacks on Intel desktops, laptops and servers, and
SGX enclaves; AMD has per-core counters (§ VII-B, not read in detail). Countermeasures (§ VI):
restrict unprivileged access to the powercap files (what Linux did), limit resolution.

**Limits.** Security paper; says nothing about counter accuracy.

**Takeaways for Everygraph.** This is why `energy_uj` is root-only on this host
(checked 2026-11-30: `Permission denied` on `/sys/class/powercap/intel-rapl:0/energy_uj`,
`perf_event_paranoid = 2`). So m9-17's energy item cannot run without the owner's hands:
either a udev rule that gives a group read access to `energy_uj`, or `CAP_PERFMON` for the
harness so it can open `power/energy-pkg/`. Either change re-opens the side channel for that
group on a multi-user host with a public IP; the safer form is a small root helper that
reads the counter only at the start and end of a harness repetition. Cost: an owner action
and one harness reader; risk: the side channel, contained by the group.

**Safe claims and do-not-claim.** Safe: "Linux restricts RAPL reads to root since
PLATYPUS." Do not cite this paper for RAPL accuracy.

**Citation leads.** Schöne et al. (Zen 2 RAPL, Cluster 2021); Raffin & Trystram 2024;
Khan et al. TOMPECS 2018; Hertzbleed (USENIX Security 2022).

**Decision proposed.** defer energy until the owner decides on access; record CPU-seconds
and GiB·s meanwhile.

## loscher-2017-targeted

```yaml
title: Targeted Property-Based Testing
authors: Andreas Löscher, Konstantinos Sagonas
year: 2017
venue: ISSTA 2017, 46-56
doi: 10.1145/3092703.3092711
record: crossref:10.1145/3092703.3092711
fulltext: local copy in the testing corpus (source recorded in docs/research/sota-testing.md)
local: /home/tux/graphlab/papers/testing/2017-loscher-targeted-pbt.pdf sha256:40ac259004fd8395f942ded40f83cc766cfe7c98732b1ae1b5bfc28ab24d726f
read: full
read_parts: [§1-6 (case studies 6.1-6.3, Table 1, Figs 4, 6), §7 related work skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [claessen-2000-quickcheck]
cited_by: []
```

**Problem and contract.** PBT with random inputs rarely hits failures that need a rare input
shape. Targeted PBT adds a user-supplied *utility value* (UV) per test; a search strategy uses
past inputs and UVs to pick the next input, to falsify properties of the form f(i) < t (§3, §5).

**How it works.** In PropEr (Erlang): `?FORALL(I, ?TARGET(Params), ... ?MAXIMIZE(UV), UV < T)`.
Strategies: hill climbing (keep the best input, sample a neighbour; §4.1) and simulated
annealing with linear or re-heating temperature (§4.2). The user writes a first-input
generator and a neighbourhood generator (e.g. for graphs: pick a new size, add and remove
random edges; Fig. 2). Hill climbing is a local search; the authors note the graph example is
convex, hence easy (§4.1).

**Results, with their conditions.** One core of an i7-4600U, 8 GB (§6).
- Graph of 42 nodes, property "max distance from the sink < 21": random PropEr found no
  counterexample in 100,000 tests, repeated 1,000 times; hill climbing found one in every run,
  after 17,666 tests on average (§4.1).
- Sensor network energy (simulated, 23.5 s per test): random PBT 1,188 tests (7 h 46 m) on
  average; Target with SA about 200 tests (2 h 12 m), 3.5x faster (§6.1, Fig. 4).
- Routing trees: after 1,000 tests the worst SA run beat the best random run after 10,000
  tests (1,000 runs; §6.2, Fig. 6).
- IFC stack machine (Hriţcu et al. bugs): mean time to failure 999 ms for random PBT with the
  hand-tuned ByExec generator, 334 ms for Target with a naive list generator, 78 ms for Target
  with ByExec (Table 1; 1,000 runs, up to 10^6 tests each).

**Limits.** Authors: needs a UV that grows toward failure, and a neighbourhood function
(§3, §4.2). Mine: the motivating property is a threshold on a monotone quantity; for logic
bugs (wrong answers) there is rarely a UV. Table 1 has no spread, only means. No comparison
with coverage-guided fuzzing.

**Takeaways for Everygraph.**
1. *Use it where a UV exists: resources.* Untracked heap bytes per node (m3-10, counting
   allocator), recursion/frontier depth, iterations to converge (PageRank, Leiden passes),
   spill bytes. These are deterministic counters, not times. Where: `crates/everygraph-memtest`
   (it already has a "hill-climb search", per the brief) and a proptest-side helper for kernel
   counters. Cost: ~100 lines over existing generators (Fig. 2's neighbourhood = add/remove
   edges, change n).
2. *Do not use it for m3-16's logic relations* except through a proxy UV such as GraphFuzz's
   output features (yan-2025-graphfuzz) or metamorphic coverage (ba-2026-coverage).
3. *Graph shapes that random generation misses.* Long paths and deep BFS levels are exactly
   the example here; our families include Path and Tree, so the gap is narrower than in
   PropEr's uniform edge lists. Cheapest test: does random `arb_graph(60)` ever produce BFS
   depth ≥ 30 in 10,000 cases? If yes, targeting adds little for depth.
4. Fixed seed in CI (1-3 minutes); longer searches nightly; commit found inputs as corpus.

**Safe claims and do-not-claim.** Safe: "search guided by a utility value found a rare graph
in ~17,700 tests where 10^5 random tests never did (one property, 1,000 repetitions)". Do not
generalise the speed-ups to properties without a monotone utility.

**Citation leads.** Hriţcu et al. [15] (the IFC stack machine and its bugs); (from memory,
verify) Löscher & Sagonas, "Automating targeted property-based testing" (ICST 2018);
Lampropoulos et al., FuzzChick, "Coverage guided, property based testing" (OOPSLA 2019);
Etna (arXiv 2603.27002, checked via arXiv API).

**Decision proposed.** adopt for resource properties (m3-10); reject for logic relations unless
a UV is found.

## maciver-2020-hypothesis

```yaml
title: "Test-Case Reduction via Test-Case Generation: Insights from the Hypothesis Reducer"
authors: David R. MacIver, Alastair F. Donaldson
year: 2020
venue: ECOOP 2020 (LIPIcs 166, tool insights paper)
doi: 10.4230/LIPIcs.ECOOP.2020.13
record: crossref:10.4230/LIPIcs.ECOOP.2020.13
fulltext: https://drops.dagstuhl.de/storage/00lipics/lipics-vol166-ecoop2020/LIPIcs.ECOOP.2020.13/LIPIcs.ECOOP.2020.13.pdf
local: /home/tux/graphlab/papers/r7-trust/2020-maciver-hypothesis-reducer.pdf sha256:3147fe9b6161c05c8fc52bad87a1790798b24393e24db02f80ce2f921a4aabe4
read: partial
read_parts: [abstract, §1, §2 (choice sequences), §4 research questions, §4.1 Csmith results (Fig. 8–9), §7]
retrieved: 2026-11-30
area: r7-trust
cites: [claessen-2000-quickcheck]
cited_by: []
```

**Problem and contract.** Random test generators produce large, messy failing inputs.
External reducers (delta debugging, C-Reduce) need a domain-specific reducer and can
produce invalid inputs. Hypothesis reduces **internally**: it records the sequence of
random choices the generator made and shrinks that sequence (delete, zero, sort, lower
blocks), re-running the generator each time. Every reduced case is one the generator could
have produced, so validity holds by construction.

**How it works.** The generator reads from a byte/choice stream; reduction passes edit the
stream with a shortlex order (shorter, then lexicographically smaller), keeping an edit if
the property still fails (§ 2–3).

**Results, with their conditions.** On Csmith programs that crash old gcc/clang versions,
C-Reduce and Picire reduce to substantially smaller programs than Hypothesis (Fig. 8, 95%
bootstrap CIs; permutation test p < 10^-5 for C-Reduce vs each other reducer, as stated);
Hypothesis's output keeps Csmith's validity guarantee, and its minimum is bounded by the
smallest program the generator can make (Fig. 9). The authors claim "good enough to be
useful", not better than external reducers (§ 4).

**Limits.** Reduction quality depends on how the generator uses the stream (bad generator
layout reduces badly). Not compared with proptest-style value-tree shrinking.

**Takeaways for Everygraph.**
1. Our property tests use proptest (value-tree shrinking); our fuzz targets use
   `arbitrary` over bytes (`crates/everygraph-format/fuzz`). A graph generator driven by an
   `arbitrary::Unstructured` byte stream gives Hypothesis-style internal reduction for free
   through libFuzzer's `-minimize_crash` or a byte-stream shrinker, and every shrunk graph
   stays valid (sorted lists, no ids ≥ n). Where: the oracle's generators
   (`crates/everygraph-oracle/src/generators.rs`) could accept a byte stream as their source
   of choices, so one generator serves proptest, fuzzing and memtest's search. Cost: an
   adapter, ~100 lines; risk: low. Alternative: keep proptest and write shrinkers by hand.
   Cheapest test: re-find one seeded bug of `toy.rs` both ways and compare the size of the
   shrunk graph (nodes + edges).
2. For memtest's searched patterns (m3-10, "findings committed as patterns"), a choice
   stream is also a compact, replayable record of a finding.

**Safe claims and do-not-claim.** Safe: "internal reduction keeps generated cases valid and
needs no domain reducer." Do not claim it yields smaller cases than C-Reduce or delta
debugging; the paper shows the opposite on Csmith.

**Citation leads.** QuickCheck (Claessen–Hughes 2000); SmartCheck (Pike 2014); Regehr et al.
C-Reduce (PLDI 2012); Zeller–Hildebrandt delta debugging (TSE 2002); Rust: `arbtest`,
`bolero` (byte-stream PBT; docs only).

**Decision proposed.** experiment — one shared byte-driven graph generator; measure shrunk
sizes on the seeded bugs before replacing anything.

## mang-2025-graph-cutting

```yaml
title: Finding Logic Bugs in Graph-processing Systems via Graph-cutting (GSlicer)
authors: Qiuyang Mang, Jinsheng Ba, Pinjia He, Manuel Rigger
year: 2025
venue: SIGMOD 2025 (PACMMOD 3(3), art. 163)
doi: 10.1145/3725300
record: crossref:10.1145/3725300 (title and venue as recorded in docs/research/sota-testing.md; DOI page returns 403 to scripts)
fulltext: owner download, 2026-11-30 (CC BY 4.0, per the paper's first page)
local: /home/tux/graphlab/papers/r7-trust/2025-mang-graph-cutting.pdf sha256:bd7e8b843445ec51a283bcbf74baca26112ebfac63254f3b23e9f29877a3cc47; poster: /home/tux/graphlab/papers/testing/2025-mang-gslicer-poster.pdf
code: https://github.com/joyemang33/GSlicer @ 6ce2e61d25a5b4bada249c69dcb60e4bb2656248 (MIT)
read: full
read_parts: [paper §1–7, Tables 1–5, Algorithm 1, Figs. 1–9, Listings 1–10 (references skimmed); code: graphs/networkx/oracles.py (all), graphs/networkx/entrance.py, found-bugs/overall.csv (all rows)]
retrieved: 2026-11-30
area: r7-trust
cites: [rigger-2020-tlp]
cited_by: []
```

**Problem and contract.** Logic bugs in graph libraries and graph databases (NetworkX,
Neo4j with Neo4j-GDS, Kùzu) without a reference implementation. Graph cutting splits V into
V1, V2 and runs the same query or algorithm on G and on the induced subgraphs G1, G2. The
oracle is `res(G1) ⊕ res(G2) ⪯ F(res(G), E_cut)`: a combination operator, a comparison,
and an adjusting function that removes what the cut edges explain (Definition 3.1).

**How it works.**
- Two divisions (§ 3.1). *Lossless*: no cut edges; the generator builds G1 and G2 first and
  takes G as their union, because a connected G has no lossless cut (§ 4.1). *Lossy*: a
  random vertex split of a generated G; the cut edges go to F.
- Theorems 3.1–3.2 prove the relations for every graph-pattern-matching query with a
  connected pattern (lossy: equality after removing matches that use a cut edge) and for
  any pattern (lossless: ⊆, and counts add with ≤).
- Table 1 gives hand-made specifications: PageRank lossless with **pairwise ranking**
  (the order of two nodes in G_i must hold in G; values are not compared); harmonic
  centrality lossless =, lossy ≤; k-core lossless =, lossy ≤ per node; SCC lossless =,
  lossy ⊇ after removing components with cut edges; APSP lossless =, lossy ≥; MST
  (positive weights) lossy ≥ on the weight sum; node similarity lossless =. Proof
  sketches for APSP, SCC and MST (§ 3.3).
- Cypher aggregates swap ⊕ for the aggregate (`COUNT`: +, ≤; `MIN`: min, ≥; § 4.3).
- Algorithm 1 mines relations: for each candidate (⊕, ⪯) with F = identity, run τ random
  small cases; keep it if none fails. 9 candidates ({∪, +, max/min} × {=, ≥, ≤}),
  τ = 20, on 366 NetworkX APIs (§ 5.3).
- The artifact compares with `eps = 1e-2` and reports NaN as a failure (`oracles.py`);
  graphs of at most 200 nodes and 1,000 edges (`entrance.py`). The paper states neither
  number.

**Results, with their conditions.**
- 39 reports: 34 confirmed or fixed (18 fixed), 3 duplicates, 2 unconfirmed ("floating-
  point issues or insufficient input validation") (Table 2). Of the 34: **11 logic bugs**,
  22 crashes or exceptions, 1 hang (Table 3). NetworkX: 4 logic, 18 crashes of 22.
- Kùzu v0.4.1, 24 h each (Table 4): GraphGenie 952 bug-inducing cases, GRev 4,428,
  GSlicer 253; unique logic bugs in the **first 100 cases** of each: 1, 3, 4. GSlicer found
  3 that both baselines missed; the baselines found 3 that GSlicer missed (bugs that do not
  depend on the data, e.g. a redundant pattern node, Listing 9). No false alarm in
  GSlicer's first 100; GraphGenie's 31,880 raw reports came mostly from one false-alarm
  rule (Listing 8).
- Libraries: differential testing across equivalent NetworkX/GDS APIs found 1 of the 4
  logic bugs; so "at least 8 logic bugs" (3 + 4 + 1 count) were missed by baselines
  (§ 5.2).
- The bug class graph cutting finds best is **data interference**: results changed by
  data that should not contribute (Kùzu's worst-case-optimal join disturbed by other
  relationship types, Listing 6; Neo4j triangles with several relation types, Fig. 1).
  A lossless union also exposed a 64-bit count overflow (Listing 3: 2^54 + 2^54 ≤ −2^63).
- Coverage: GSlicer 34.8 % lines of Kùzu against 89.3 % for the unit tests; with both,
  89.4 %. **None of its Kùzu logic bugs was in a line the unit tests missed** (§ 5.3).
- Mined relations: 102 of 366 APIs (≈ 28 %) pass at least one of 9 identity relations;
  no gain beyond 7 relations (Fig. 8). A manual check of 10 mined relations found
  **2 wrong** because τ = 20 cases were too few (§ 5.3). Designing relations by hand took
  25 min for 10 algorithms, 7 with at least one valid relation (§ 5.4).
- Run time is about 99 % in the system under test (Fig. 9).

**Limits.** Small graphs; one tolerance for every float kernel (artifact); bounds-only
relations are weak where results are not monotone under subgraphs; nothing for randomised
kernels (`rand()`, random-walk embeddings) or writes (§ 6). The baseline comparison is
on one system and the first 100 reports of each tool, deduplicated by hand.

**Takeaways for Everygraph.**
1. **Unchanged:** m3-16's R2 (disjoint union) and R3 (induced-subgraph bounds) are this
   method, and our version should compare **exactly** where the semantics allow
   (integers, dyadic weights, `ExactSum` totals). The full read adds the reason: two of
   GSlicer's 39 reports were dropped as "floating-point issues", which an exact relation
   would not produce. Where: `crates/everygraph-oracle` (`metamorphic.rs`, m3-16).
2. **Corrected count:** the evidence is 11 confirmed logic bugs (Table 3), not the 14
   counted from the CSV in round 1 (that count included unconfirmed and duplicate rows),
   and 22 confirmed crashes. The "≥ 8 logic bugs missed by baselines" in m3-16's text
   is the paper's own figure and holds.
3. **New, for m3-16's PageRank row:** the paper avoids value relations for PageRank and
   checks only pairwise order. m3-16's R2 for PageRank (`(n1/n)·PR_1(v)` with no
   dangling nodes) is stronger and correct only under that condition; keep the condition
   in the generator (no dangling node in either part, or a dangling rule that stays
   inside a component) and add the order relation as the fallback when it fails.
4. **New:** the class it finds is data interference. Our analogue is a view or filter
   whose result changes when unrelated edge types, loops or isolated parts are present.
   Run R2 with G2 drawn from a different generator from G1 (other edge types, loops,
   weights), not two copies of one shape.
5. **New:** relations mined by running the code are not evidence until a person checks
   them (2 of 10 wrong at τ = 20). If m3-16 ever mines relations, treat each as a
   proposal, as our rule on agent-written tests already says (synthesis § 3.3).
6. Unchanged: crashes dominate the NetworkX yield; our fuzz targets cover that class.
7. Coverage did not predict these bugs (all in covered lines): coverage targets alone do
   not measure m3-16's value; count kills on seeded bugs instead (synthesis § 3.3).

**Safe claims and do-not-claim.** Safe: "graph cutting found 39 previously unknown bugs in
NetworkX, Neo4j and Kùzu, 34 confirmed, 11 of them logic bugs (Mang et al. 2025, Tables
2–3)"; "in 24 h on Kùzu it found 4 unique logic bugs in its first 100 reports against 1
and 3 for GraphGenie and GRev, and no false alarm". Do not claim that it beats the
baselines in general: the comparison is one system, one version, first 100 reports, and
the baselines found 3 bugs it missed.

**Citation leads.** GraphGenie (Jiang et al. ICSE 2024); GRev (Mang et al.); Gamera
(PVLDB 2023); GDsmith; GDBMeter (TLP for graph DBs); GraspDB (write operations); Ba and
Rigger CERT and DQP (already carded); Barr et al. 2014 oracle-problem survey.

**Decision proposed.** adopt — build R2/R3 exactly, as m3-16 plans, with takeaways 3 and
4 added to its scope.

## maricq-2018-variability

```yaml
title: Taming performance variability
authors: Aleksander Maricq, Dmitry Duplyakin, Ivo Jimenez, Carlos Maltzahn, Ryan Stutsman, Robert Ricci, Ana Klimovic
year: 2018
venue: OSDI '18 (13th USENIX Symposium on Operating Systems Design and Implementation)
doi: none (USENIX open access)
record: s2:8656f70fa157ff0801b0160783ec932c62a78d06 (DBLP conf/osdi/MaricqDJMSRK18)
fulltext: https://www.usenix.org/conference/osdi18/presentation/maricq
local: /home/tux/graphlab/papers/measurement/2018-maricq-taming-variability.pdf sha256:0167078e2f7c5bf3023d519a4abeeabf40d4b39110e68cd98068e305415edc48
read: partial
read_parts: [abstract, §2 (statistics), §4 (variability, normality Fig. 3, stationarity), §5 (CONFIRM, Fig. 5-6, Table 4), §7.1-7.6 lessons; §3 dataset and §6 (outlier servers, MMD test) skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [abedi-2017-rmit, georges-2007-rigorous, hoefler-2015-benchmarking]
cited_by: [duplyakin-2023-ordering, bulej-2020-duet]
```

**Problem and contract.** How variable are "identical" bare-metal servers, and how many
repetitions does an experiment need for a 95% CI of the median within r = 1%? Data: nearly
900,000 points from 835 CloudLab servers over 10 months; memory (STREAM), disk (fio),
network (ping, iperf3) microbenchmarks; `blkdiscard` before each disk run.

**How it works.** CONFIRM (§ 5): for subset sizes s = 10, 11, ..., draw c = 200 random
subsets without replacement, compute the nonparametric median CI of each, average the
bounds, and stop at the first s whose mean CI fits within +-r. No closed form; it needs a
large pilot data set.

**Results, with their conditions.**
- § 4, Fig. 3: Shapiro-Wilk rejects normality for 710 of 713 configurations - pooled across
  servers. Within one server (servers with >= 20 memory points, 42,680 points) roughly half
  (26,695 points) can be taken as normal.
- § 7.5 with Fig. 5: CoV 1.0% -> 12 repetitions; CoV 5.0% -> 121; CoV 8.1% -> 670 (HDD
  groups of 82-88 disks, random reads). § 5, Fig. 6: CoV and the needed count are not
  tightly linked, because outliers and multi-modal data slow the median CI.
- Table 4: one bad server among 10 raises the recommended count 2.1-5.9x.
- § 7.1: the order of benchmarks changed STREAM bandwidth up to 3x until reboot (physical
  memory placement on unbalanced DIMM channels).
- § 7.4, Fig. 8: an SSD showed a periodic pattern over months despite `blkdiscard`
  before every run; earlier runs affect later ones "through multiple reboots".

**Limits.** Microbenchmarks, not applications; pooled multi-server data drives the
normality and count results; CONFIRM requires many prior samples; CloudLab-specific.

**Takeaways for Everygraph.**
1. Our `repetitions_for` (stats.rs) uses (1.96 sqrt(pi/2) sigma / (h m))^2 with sigma from
   the MAD. For CoV 1/5/8.1% and h = 1% it gives 7 / 151 / 396 against CONFIRM's
   12 / 121 / 670 (my arithmetic). The MAD ignores the outliers and modes that drive
   Maricq's counts. Keep it labelled "estimate"; add an empirical check: subsample the
   counted repetitions of past official runs (CONFIRM-style) when >= 10 exist.
2. Memory-state carry-over (§ 7.1) is plausible for us: long boots, 50+ GB working sets,
   THP. Record per repetition `thp_fault_alloc` and `thp_fault_fallback` deltas from
   /proc/vmstat (no root needed) and test whether times correlate with fallback.
3. Drive state carries over for weeks (§ 7.4): supports the earlier review's challenge 1
   (record drive state) and interleaving writers with readers only by opt-in.
4. "Performance data is rarely normal" in sota-measurement.md § 2 overstates this paper:
   pooled data was non-normal; single-server data was often normal. Our nonparametric
   choice still stands (it is valid either way).

**Safe claims and do-not-claim.** Safe: "a 1% / 95% median CI needed 12 to 670
repetitions as CoV went from 1% to 8.1% (Maricq et al. 2018, § 7.5)". Do not say counts
follow from CoV alone, or that single-machine data is non-normal per this paper.

**Citation leads.** Duplyakin et al. 2023 (ordering); confirm.fyi service; Gretton et al.
kernel MMD two-sample test; Farley et al. (EC2 CoV, cited in § 7.5).

**Decision proposed.** adopt: vmstat THP counters per row; experiment: empirical
subsampling check of `repetitions_for`.

## mcconnell-2011-certifying

```yaml
title: Certifying Algorithms
authors: R. M. McConnell, K. Mehlhorn, S. Näher, P. Schweitzer
year: 2011
venue: Computer Science Review 5(2)
doi: 10.1016/j.cosrev.2010.09.009
record: crossref:10.1016/j.cosrev.2010.09.009
fulltext: https://people.mpi-inf.mpg.de/~mehlhorn/ftp/CertifyingAlgorithms.pdf (authors' preprint, Aug. 2010)
local: /home/tux/graphlab/papers/r7-trust/2011-mcconnell-certifying.pdf sha256:847e8cb6ff8d0cb9b80503a67da15de93a04e1e65a6af235432e806e60b412c3
read: partial
read_parts: [abstract, contents, §1, §2.1–2.5 (bipartite, components, shortest-path trees incl. Fig. 4, matching), §3 (program failures), §5.3–5.8 (weakly certifying, efficiency, objection), §6 (checkers), §7 (advantages), §9.7–9.8 (numerical algorithms, guide to literature), §10.1 (Monte Carlo), §15; not read: §2.6, §4, §5.1–5.2, §8, §9.1–9.6, §10.2–14 (other problems: planarity, LP duality, convex hulls, matrices, cycle bases, verification)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Problem and contract.** A certifying algorithm returns, with its output y, a witness w
such that a simple checker can confirm that y is correct for input x, without trusting the
algorithm. Checkers should be correct, about linear time, and logically simple (§ 6).

**How it works (graph cases read).**
- Bipartiteness (§ 2.1): a 2-colouring, or an odd cycle.
- Connected components (§ 2.2): per vertex (component number i, rank j within it) such
  that every vertex except one per component has a lower-ranked neighbour in the same
  component; check each edge joins equal component numbers, and that exactly one vertex per
  component is "unmarked". This proves both "not over-merged" and "not over-split".
- Shortest-path trees (§ 2.4): D(s) = 0; D(v) ≤ D(u) + c(u, v) for every edge; every v ≠ s
  has a justifying edge with equality. **Valid only for positive costs.** With zero-cost
  edges, Fig. 4 gives a wrong D (all 0 on a zero-cost cycle not reachable at cost 0) that
  passes; the fix is an integer k(v) with k(u) < k(v) along every zero-cost justifying edge.
- Maximum matching (§ 2.5): an odd-set cover (Edmonds); planarity (§ 2.6): an embedding or
  a Kuratowski subgraph. LEDA 2.0's planarity test was wrong for planar graphs (§ 3).

**Results, with their conditions.** A position paper and survey; no experiments. The
evidence is the LEDA experience and the program-failure list (§ 3).

**Limits.** Certificates must be produced by the algorithm, which costs output space and
code. Floating-point outputs (PageRank, closeness) have no exact certificate; only residual
bounds (§ 9.7, not read in detail).

**Takeaways for Everygraph.** Our invariant checks (`crates/everygraph-oracle/src/
invariants.rs`) look like certificates but are weaker in three places, checked against the
code on 2026-11-30:
1. **SSSP** (`sssp`, l. 515–544) checks exactly § 2.4's three conditions, with a tolerance.
   Zero weights are allowed and "cost nothing on a path" (`docs/spec/graph-semantics.md`
   l. 341). So an output that under-reports distances on a zero-weight cycle passes
   (Fig. 4). With the tolerance, a cycle of weights below the tolerance can do the same.
   Fix: the kernel returns its parent pointers (or hop counts) and the checker requires
   hops(parent) < hops(v); or the checker follows parents to the source.
2. **WCC** (l. 97–106: labels are smallest ids, and constant along edges) accepts an
   **over-merged** output: two components with one label pass. Fix: § 2.2's certificate
   (a parent or rank per node), or a union-find recount in the checker.
3. **Core numbers** (`cores`, l. 546–565: core ≤ degree, and at least k neighbours with
   core ≥ k) prove only a lower bound: an all-zero output passes. Fix: a peeling order as
   witness (each node has at most k(v) neighbours later in the order, k non-decreasing
   along it), or the h-index fixed-point iteration from degrees in the checker.
Where it matters: wherever the invariants are the only check — graphs above the Python
references (tier 2 and larger, the LDBC profile aside) and the memtest and regime runs.
On tier 1, the in-process references and Python references catch these outputs already.
Cost: about 100 lines; witnesses add one u32 per node to the kernel outputs (optional,
test-only). Cheapest test: feed each checker the three wrong outputs above; all three
must fail. Today they pass (inference from the code; not run).

**Safe claims and do-not-claim.** Safe: "for positive weights, three local conditions
certify a shortest-path tree; zero weights need a stronger witness." Do not call our
invariants certificates until the three gaps are closed.

**Citation leads.** Mehlhorn–Näher LEDA book (1999); Alkassar et al. "Verification of
certifying computations" (CAV 2011); Montresor et al. (k-core by local h-index, 2013);
Lü et al. Nature Comms 2016 (h-index and coreness).

**Decision proposed.** adopt — close the three checker gaps; small, and it makes the
large-graph runs self-checking.

**Round 2 (2026-11-30), wider partial read.** The unread sections treat problems we do
not compute (planarity, convex hulls, linear systems, cycle bases) or the theory of
verification; T2 rests on §2.2 and §2.4, which were read, and on our own code (checked
again on main 165e8b75: `invariants.rs` l. 97–106, 515–544, 546–565 unchanged). Added
from §5.4: "for some problems, e.g., testing bipartiteness, maximum flow, matchings ... the
cost of checking the witness is negligible"; certification of planarity costs 2–10×.
§9.8: "a spanning tree certifies connectivity", which is the witness proposed for WCC.
§10.1: Monte Carlo algorithms resist deterministic certification: for randomized
heuristics such as Leiden there is no witness of optimality, only structural checks.

## mckeeman-1998-differential

```yaml
title: Differential Testing for Software
authors: William M. McKeeman
year: 1998
venue: Digital Technical Journal 10(1), 100-107
doi: none
record: s2:fc881e8d0432ea8e4dd5fda4979243cac5e4b9e3 (DBLP journals/dtj/McKeeman98; not in Crossref)
fulltext: http://web.archive.org/web/20230306000947/https://www.hpl.hp.com/hpjournal/dtj/vol10num1/vol10num1art9.pdf (archived publisher page, HP Labs DTJ archive; the live URL no longer answers)
local: /home/tux/graphlab/papers/r7-trust/1998-mckeeman-differential.pdf sha256:6654673b0a9930c9dfbe24a9ed25bc2ed237fb982c4b957c5f5c64915ad13694
read: full
read_parts: [all 8 pages, Table 1]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [zhuang-2023-gamera, hua-2023-gdsmith, ba-2024-dqp, rigger-2022-intramorphic]
```

**Problem and contract.** The oracle for random tests of C compilers at DIGITAL: feed the same
generated program to several comparable compilers; a differing output, a crash or a hang is a
candidate bug. Crashes and hangs of the tested compiler count; those of comparison compilers
are discarded.

**How it works.** Seven levels of generated input: random characters, lexemes, syntactically
correct, type-correct, statically conforming, dynamically conforming, "model-conforming" C.
A stochastic grammar with rule probabilities; recursion weighted so expected lengths are finite.
Undefined behaviour is filtered after the fact: a differing test is regenerated with each
operator replaced by a checking function; if a check fires, the test is discarded (level 6).
Level 7 starts from a template that prints every variable, so differences become visible;
floats printed to a few digits to ignore rounding. Results are sorted into crash, loop, abend
and diff directories; each candidate is reduced by 23 transformations (remove a statement,
change a constant to 1, ...) until a fixed point; 500-600-line programs shrink to a few lines,
often using 10,000+ compiler runs.

**Results, with their conditions.** Table 1 lists bugs reproducible by short inputs:
spurious diagnostics, wrong constant folding, crashes on `1E1000`, ignored `++`, a 20-minute
compile for `1 >> INT_MAX`, nested parentheses (10 → spurious diagnostic, 100 → crash,
10,000 → server crash). No counts of bugs or runs.

**Limits.** Experience report; no numbers on yield. Differential testing needs comparable
systems and misses bugs common to all of them; implementation-defined behaviour gives false
alarms. The author also notes the social side: teams with a backlog reject robot-found bugs.

**Takeaways for Everygraph.**
1. *Our references are this.* NetworkX/igraph/scipy references are differential testing; the
   semantics table (`oracle/SEMANTICS.md`) is the "implementation-defined" filter McKeeman
   applied after the fact. Keep the filter explicit: a difference in a convention (loop
   weight, tie-break) is a semantics row, not a tolerance.
2. *Reduce before reporting.* Our proptest shrinking covers generated graphs; failures on
   corpus or fuzz graphs need a reducer too (delete an edge, delete a node, renumber, merge
   components) applied until a fixed point. Where: `everygraph-oracle` (a `reduce` command).
   Cost: ~150 lines. Test: reduce a failing case of each `toy.rs` bug; expect ≤ 10 edges.
3. *Inputs include flags.* "The very first test with generated compiler flags" found a bug:
   generate configurations (threads, chunk size, budget, storage) with the graph, as the
   determinism grid does; sample them per test (groce-2012-swarm).
4. *Size extremes.* The parentheses row is a reminder: generate a few extreme shapes (path of
   10^5 nodes, hub of 2^16) in the nightly tier for recursion and stack depth.

**Safe claims and do-not-claim.** Safe: "differential testing compares comparable systems on
generated inputs; it needs filtering of undefined behaviour and test reduction (McKeeman
1998)". Do not cite it for any effectiveness number; it has none.

**Citation leads.** (from memory, verify) Csmith (Yang et al. PLDI 2011); C-Reduce (Regehr et al. PLDI 2012) for
reduction; Rigger's NoREC/PQS/TLP and DQP (ba-2024-dqp) as the modern database descendants.

**Decision proposed.** adopt (automatic reducer for oracle failures; keep semantics filter
explicit).

## mcsherry-2015-cost

```yaml
title: "Scalability! But at what COST?"
authors: Frank McSherry, Michael Isard, Derek G. Murray
year: 2015
venue: HotOS XV (USENIX)
record: s2:d133ef683d10af9102dad8a2a974b388fa42526a (DBLP conf/hotos/McSherryIM15)
fulltext: https://www.usenix.org/system/files/conference/hotos15/hotos15-paper-mcsherry.pdf
local: /home/tux/graphlab/papers/measurement/2015-mcsherry-cost.pdf sha256:8a818ed9f06ee1a735974d7772d57737e7839657d1b38c0030151f11fb3b8eda
code: https://github.com/frankmcsherry/COST (MIT; not re-read here; built under bench/ by PR #250)
read: full
read_parts: [§1–5 (short paper), Fig. 2–6]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [mehrotra-2024-sok]
```

**Problem and contract.** Scalability numbers hide inefficiency. COST (Configuration
that Outperforms a Single Thread) is the hardware a parallel system needs before it beats
a competent single-threaded implementation of the same task.

**How it works.** Single-threaded Rust implementations of PageRank and connectivity
(label propagation; union-find with weighted union) over the same graphs as published
systems, on a 2014 laptop, data from SSD (vertex order or Hilbert order).

**Results, with their conditions.** Connectivity on twitter_rv: union-find from SSD 15 s
(Fig. 4, one thread), faster than published 128–512-core runs; GraphLab reported 3.6 s on
512 cores, COST 512; GraphX has unbounded COST (no configuration beat one thread) (§ 3–4).
Edge order matters for one thread too (vertex vs Hilbert order).

**Limits.** 2015 systems, distributed platforms; a short opinion paper with simple
experiments.

**Takeaways for Everygraph.** Already adopted: the COST line in m3-12 (S9) and m8-03 rule
6; the COST code is built under `bench/` (PR #250). For us COST also has a budget form:
the smallest *memory budget* at which our out-of-core run beats a one-thread in-RAM run
of the COST code. Report it beside the thread COST in the capacity curve. Cost: one more
column. Licence: MIT, kept under `bench/` only.

**Safe claims and do-not-claim.** Safe: "a single thread on a laptop beat several
distributed graph systems in 2015." Do not imply modern single-machine systems have high
COST without measuring them.

**Citation leads.** Graphalytics; GAP; "A Distributed Graph Processing Benchmark"? (not
chased); McSherry's blog follow-ups.

**Decision proposed.** adopt (already planned); add the budget form of COST.

## mehrotra-2024-sok

```yaml
title: "SoK: The Faults in our Graph Benchmarks"
authors: Puneet Mehrotra, Vaastav Anand, Daniel Margo, Milad Rezaei Hajidehi, Margo Seltzer
year: 2024
venue: arXiv preprint (manuscript submitted to ACM)
arxiv: 2404.00766
record: arxiv:2404.00766
fulltext: https://arxiv.org/pdf/2404.00766
local: /home/tux/graphlab/papers/measurement/2024-mehrotra-sok-graph-benchmarks.pdf sha256:f0934b56aa26181ce85b64884fc6b5796113831e0c2459552209f3123df72ad2
read: partial
read_parts: [abstract, §1, §2 literature study (PageRank usage, dataset use), §3.1 vertex ordering, §3.2 zero-degree vertices (Table 5, Fig. 9–10), §4 best practices (all)]
retrieved: 2026-11-30
area: r7-trust
cites: [iosup-2016-graphalytics]
cited_by: []
```

**Problem and contract.** Graph-processing papers compare systems with hidden dataset
choices. A literature study plus experiments on Galois, Gemini, Ligra and GraphChi show
which choices move results.

**Results, with their conditions.** Degree ordering ran PageRank about 40% faster than the
default ordering on Twitter-2010 (GraphChi; §3.1). Zero-degree vertices are 32%
(Twitter-2010), 37% (citPatents) and 47% (friendster: 124,836,179 vertices, 59,227,813
isolated, 65,608,366 not) of vertices (Table 5). BFS from a zero-degree root is about 10×
"faster" (§1, Fig. 9); removing zero-degree vertices from R-MAT graphs speeds up triangle
counting increasingly from scale 23 (Fig. 10). PageRank: over 55% of uses time one or a
fixed number of iterations, about 20% time to convergence, 25% do not say (§2).
Best practices (§4): Smooth Kronecker instead of R-MAT/Kronecker; dataset hashes and
DOIs; GAIL-style metrics (edges traversed, memory requests per edge, time per request);
report preprocessing and its time; **report PageRank time to convergence** (with edges
traversed); triangle counting states direction, triangle type (trust triangles
recommended) and exactness, and must not depend on ids; at least three orderings
(default, degree, reverse degree), never different orderings per system; non-zero-degree
start nodes, reported; packed graphs, with total and zero-degree counts stated.

**Limits.** Experiments on a few older systems; recommendations by the authors, not
validated by a user study.

**Takeaways for Everygraph.** m8-03's protocol rules 1–3 and 5 match §4 at the source.
Two differences: (a) SoK prefers **time to convergence** for PageRank; m8-03 rule 4 asks
for both convergence and per-iteration — keep both, but make convergence the headline
and add edges traversed (our work counters). (b) SoK adds "triangle type for directed
graphs" and "dataset DOIs": add both to rule 4 and rule 1. For our own results: ADR 0014
already makes a renumbered graph "another input"; for unique-answer kernels (triangles,
WCC, core numbers) results must not depend on ids — the m3-16 relabel relation (R1) checks
that.

**Safe claims and do-not-claim.** Safe: "vertex ordering and isolated vertices change
graph-benchmark times by large factors; Friendster as distributed has 47% isolated
vertices." Do not cite the 40% as general: one system, one graph.

**Citation leads.** GAIL (Beamer et al. IISWC 2015); Smooth Kronecker (Seshadhri et al.);
Graphalytics; Vigna on PageRank benchmarks; Besta et al. dataset diversity.

**Decision proposed.** adopt — amend m8-03 rules 1 and 4 as above.

## meng-2025-revisiting

```yaml
title: Revisiting Graph Analytics Benchmark
authors: Lingkai Meng, Yu Shao, Long Yuan, Longbin Lai, Peng Cheng, Xue Li, Wenyuan Yu, Wenjie Zhang, Xuemin Lin, Jingren Zhou
year: 2025
venue: SIGMOD 2025 (PACMMOD 3(3))
doi: 10.1145/3725345
arxiv: 2506.21811
record: arxiv:2506.21811 (v2); crossref:10.1145/3725345
fulltext: https://arxiv.org/pdf/2506.21811
local: /home/tux/graphlab/papers/measurement/2025-meng-revisiting-graph-analytics-benchmark.pdf sha256:73c7dba831837b31d7f88441aef1a5e7b26f48b38e98b8d1ecb5f4895367fb60
read: partial
read_parts: [abstract, §1 (critique of LDBC Graphalytics), §2 algorithm selection (Table 1), §3 generator goals; the 2026-11 review read the main text in full (sota-measurement.md row 19) — usability scores not re-read]
retrieved: 2026-11-30
area: r7-trust
cites: [iosup-2016-graphalytics]
cited_by: []
```

**Problem and contract.** Graph-analytics benchmarks choose algorithms and generators
poorly and ignore usability. The authors propose eight core algorithms (PR, SSSP, LPA,
WCC, triangle counting, betweenness, k-clique, core decomposition; § 1), a generator (FFT-DG)
with knobs for density and diameter, and an LLM-scored API-usability test.

**Results, with their conditions.** Seven distributed and single-machine platforms
(GraphX, PowerGraph, Flash, Grape, Pregel+, Ligra, G-thinker). The usability scores
correlate with human ratings at ρ = 0.75 / 0.714 (as recorded by the earlier review; code
never executed by the LLM).

**Limits.** Usability by LLM is weak evidence; the generator controls density and diameter
but not the degree distribution (earlier review).

**Takeaways for Everygraph.** Its critique of Graphalytics' algorithm set (heavy on
community-style kernels, missing core decomposition, triangles, k-cliques and betweenness) matches our catalog
choices; if we publish a Graphalytics table (m8-11), add core numbers and triangles from this
set beside it. Generators with density and diameter knobs are worth one sweep for kernel
scaling claims (with GIRG from sota-measurement challenge 8), not for communities.
Usability scoring by LLM: reject.

**Safe claims and do-not-claim.** Safe: "a 2025 benchmark proposal adds core decomposition, triangles,
k-cliques and betweenness to Graphalytics' set." Do not cite its usability scores as evidence.

**Citation leads.** LDBC-DG; Graph500; Bläsius & Fischbeck (GIRG validity).

**Decision proposed.** monitor; reject the usability method.

## mohan-2018-crashmonkey

```yaml
title: Finding Crash-Consistency Bugs with Bounded Black-Box Crash Testing
authors: Jayashree Mohan, Ashlie Martinez, Soujanya Ponnapalli, Pandian Raju, Vijay Chidambaram
year: 2018
venue: OSDI 2018; extended in ACM TOS 2019
doi: none for OSDI (USENIX open access); arXiv 1810.02904
arxiv: 1810.02904
record: s2:2fce5f616140790a8b3de438c3c159a618a53681
fulltext: https://www.usenix.org/conference/osdi18/presentation/mohan (copy taken by the earlier review)
local: /home/tux/graphlab/papers/testing/2018-mohan-crashmonkey.pdf sha256:9c40ba65270483ab7802ffc32acb1860b1f9f19d541309ea721415def2d46128
read: partial
read_parts: [abstract, §1, §3 bug study, §4 B3 bounds and limits, §5 ACE phases, §6.1–6.3 results and performance]
retrieved: 2026-11-30
area: r7-trust
cites: [pillai-2014-alice]
cited_by: [leblanc-2023-chipmunk]
```

**Problem and contract.** Test file systems for crash-consistency bugs without kernel
annotations. Bounded black-box crash testing (B3): enumerate all short workloads in a
bounded space and crash only after persistence points (fsync, fdatasync, sync).

**How it works.** §3: a study of 26 reported bugs: all needed a crash right after a
persistence point; most needed ≤ 3 core operations on a few files from a small initial
image. ACE generates every workload in those bounds (phases: operations, arguments,
persistence points, dependencies); CrashMonkey records block I/O with a wrapper device,
replays it up to each persistence point, and checks only what was explicitly persisted.

**Results, with their conditions.** 3.37 million workloads per file system in two days
on 65 Chameleon nodes (48 h, Linux 4.16); 24 of the 26 known bugs reproduced; 10 new
bugs, all in btrfs and F2FS; none new in ext4 or xfs (abstract, §6.1).

**Limits (§4.4).** No guarantee of finding all bugs; no crash inside an operation (the
authors note 2^n states per n-block operation); kernel module and root needed.

**Takeaways for Everygraph.** Our in-process model already crashes *inside* the write
sequence at every op (stronger than B3's after-persistence-point crashes) and is cheap.
B3's lesson that transfers is the **small scope**: short exhaustive workloads find most
bugs. Our m2-13 resume tests should be exhaustive over short phase sequences (≤ 3 phases,
crash at every op, resume under another thread count and budget), not random long runs.
Not for CI: kernel module.

**Safe claims and do-not-claim.** Safe: "all 26 studied file-system crash bugs needed a
crash after a persistence point; small bounded workloads reproduced 24 (Mohan et al.)".
Do not claim B3-style coverage for our container: we test our protocol, not file systems.

**Citation leads.** Chipmunk; Hydra (Kim et al. SOSP 2019); dm-log-writes; Jaffer et al.
2019.

**Decision proposed.** monitor; adopt the small-scope rule for m2-13 tests.

## muller-2018-aggregation

```yaml
title: Reproducible Floating-Point Aggregation in RDBMSs
authors: Ingo Müller, Andrea Arteaga, Torsten Hoefler, Gustavo Alonso
year: 2018
venue: IEEE 34th International Conference on Data Engineering (ICDE 2018), 1049–1060
doi: 10.1109/ICDE.2018.00098
record: openalex:W2789037937 (arXiv 1802.09883, extended version)
fulltext: https://arxiv.org/abs/1802.09883
local: /home/tux/graphlab/papers/numerics/2018-muller-repro-aggregation-rdbms.pdf sha256:49cfc5939a00f6244fb0cc528c19a06aa20021d7ced1ef33631ef125ac6d935a
read: full
read_parts: [§I–VII, Fig. 4, Fig. 10, Tables II–IV; appendix skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [demmel-2015-reproducible, arteaga-2014-bitrep]
cited_by: []
```

**Problem and contract.** GROUP BY with SUM over floats that gives the same bits for any
physical order, thread count and partitioning ("data independence"). Motivation includes
a graph case: PageRank on permutations of web-Google (900 k pages) swapped the ranks of
about 10–20 pages from run to run (§I).

**How it works.** A drop-in type repro<T,L> (L levels of pre-rounding, after Demmel–
Nguyen and Arteaga; SIMD version RSumSimd, §III). Naive use in hash aggregation costs
4–12× (§IV, Fig. 4: 16 groups; "between 4× and 12× slower … than with integers or IEEE
floats"; about 12 FP ops and 4 loads/stores per level per add). Fix (§V): summation
buffers. Each group keeps a small buffer of raw values plus its repro state; values are
appended and summed in a vectorized batch when the buffer is full; partitioning (fan-out
256, recursive) keeps buffers in cache; per-thread private tables are merged into a
shared table with repro += repro.

**Results, with their conditions.** 2× Xeon E5-2630 v3 (16 cores, HT and frequency
scaling off), n = 2^30 key/value pairs, 2^0..2^30 groups:
- Slowdown vs built-in floats, geometric mean over group counts (Table III/§VI-D):
  1.87–2.35 for float-based types, 2.12–2.41 for double-based; up to more than that
  for 2^8–2^12 groups and for almost distinct keys (> 2^26 groups).
- End to end, TPC-H Q1 in MonetDB with DOUBLE columns (Table IV, CPU time): +14.4%
  unbuffered, +2.7% with summation buffers; sorting the input instead: 727% of baseline.
- Integers cost what floats cost in the same operator (Fig. 4).

**Limits.** One machine; aggregation in isolation is the worst case; DECIMAL baselines
are unbuffered. Not exact: L levels set the precision. The paper notes integer sums can
also be non-reproducible on overflow (footnote 6).

**Takeaways for Everygraph.**
1. Our case "schedule-dependent sums" (bucket aggregation of (community, community,
   weight) triples in out-of-core Leiden; future m4-03 aggregation) is their GROUP BY.
   Their best float answer costs about 2×; their integer baseline costs 1×. Our fixed-
   point i64 is that integer baseline. This is the strongest evidence that fixed point
   is the least-cost mechanism for per-group sums. Keep R5.
2. Sorting to fix the order cost 7× CPU on Q1: do not fix order by sorting buckets in
   the aggregation path (sota-numerics option A rejected; this confirms it).
3. Summation buffers are a pattern for any per-entity float sum we cannot make integer:
   buffer, then sum in a fixed or exact way. Applies to map tiles with float payloads.
4. Their PageRank example is a citable fact for the docs: float order changes ranks,
   not only last bits (10–20 swaps on 900 k pages).

**Safe claims and do-not-claim.** Safe: "reproducible float GROUP BY costs about 2× in
isolation and 2.7% end to end on TPC-H Q1 with summation buffers (Müller et al. 2018)".
Do not claim 2.7% for aggregation-heavy graph kernels: Q1 is dominated by other work.

**Citation leads.** Cieslewicz and Ross 2007 (adaptive aggregation); Müller et al.
SIGMOD 2015 (cache-efficient aggregation); Goodrich and Eldawy SPAA 2016.

**Decision proposed.** adopt as evidence (docs, ADR 0014 rationale for fixed point);
nothing to build.

## mytkowicz-2009-wrongdata

```yaml
title: Producing wrong data without doing anything obviously wrong!
authors: Todd Mytkowicz, Amer Diwan, Matthias Hauswirth, Peter F. Sweeney
year: 2009
venue: ASPLOS XIV, pp. 265-276
doi: 10.1145/1508244.1508275
record: crossref:10.1145/1508244.1508275 (s2:3886c40229b3de318de668e0c0f4202079eb6f55)
fulltext: local copy from the earlier review (sota-measurement.md row 7; source URL not recorded); ACM PDF https://dl.acm.org/doi/pdf/10.1145/1508244.1508275 not fetched
local: /home/tux/graphlab/papers/measurement/2009-mytkowicz-wrong-data.pdf sha256:a630a6a2dd7569d81afb0c3e471eaebc8e36f7b316fcfa471d86e68939bb0a3c
read: partial
read_parts: [abstract, §1 (Fig. 1 micro-kernel), §3 setup, §4.1 link order (Fig. 2), §6 survey (summary), §7.1 setup randomization (Fig. 6-7), §7.2 causal analysis; §4.2 environment size and §5 skimmed; plots garbled in the text extract]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [kalibera-2013-rigorous, curtsinger-2013-stabilizer, duplyakin-2023-ordering, laaber-2019-microbenchmarking]
```

**Problem and contract.** Shows "measurement bias": a setup factor that looks irrelevant
changes the conclusion. Question used: speedup of gcc -O3 over -O2 (cycles(O2)/cycles(O3))
on SPEC CPU2006 C programs; Pentium 4, Core 2 and the m5 O3CPU simulator; gcc and icc.

**How it works.** Two factors: UNIX environment size (moves the stack start) and link
order of .o files (moves code). Two remedies: setup randomization (measure each system in
many random setups and compare the distributions) and causal analysis (intervene on the
suspected cause and check the effect disappears).

**Results, with their conditions.**
- § 1, Fig. 1(b): changing the size of an unused environment variable changed a
  micro-kernel's time "frequently by about 33% and once by almost 300%" (Core 2).
- § 4.1, Fig. 2(a): perlbench compiled 33 times (default, alphabetical, 31 random link
  orders), 5 runs each; O3 speedup ranged 0.92-1.10 on Core 2, i.e. O3 is a slowdown or a
  speedup depending on link order. The best link order differs between machines.
- § 7.1.1, Fig. 6: suite-average O3 speedup varied by 7% across 66 memory layouts.
- § 7.1.2, Fig. 7: 484 setups (22 link orders x 22 environment sizes), 3 runs each:
  perlbench O3 speedup 1.007 +- 0.003 (95%).
- § 6: of 133 papers (ASPLOS, PACT, PLDI, CGO), 88 had an evaluation section; none
  adequately considered measurement bias.

**Limits.** 2008 hardware and compilers; single-threaded C; training-size inputs (Kalibera-
Jones 2013 later found smaller layout effects at reference sizes). Effects are about
alignment of hot loops and stack variables; multi-second, memory-bound parallel kernels
may be less sensitive - unmeasured for us.

**Takeaways for Everygraph.**
1. Cheap randomization of the environment: the harness launches every repetition through
   `systemd-run --scope`; it can add a padding variable of random length (seeded, recorded
   per row) to the child's environment. Stack alignment then varies across repetitions and
   its effect becomes variance, not bias. Cost: ~10 lines; risk: none. Test: kernels-orkut
   n = 10 with and without padding, compare the CI widths and medians.
2. Link-order randomization needs several builds of each binary; reserve it for A/B claims
   under ~5% (D4-style "no cost") where the evidence would otherwise be one layout.
3. Our existing big effects (D3 u64 +71-87%, D14/D15) are far above the 0.92-1.10 range
   and need no setup randomization.

**Safe claims and do-not-claim.** Safe: "one perlbench conclusion flipped with link order
(0.92-1.10, Mytkowicz et al. 2009, Fig. 2a)". Do not say layout bias is 10% for any program
on current CPUs, or that it applies to our kernels without a test.

**Citation leads.** Curtsinger-Berger 2013 (Stabilizer); Kalibera-Jones 2013 (reference
sizes); DataMill (randomized environments, cited by Papadopoulos 2019); Ioannidis 2005.

**Decision proposed.** experiment: environment padding per repetition (cheap); defer
link-order builds until a sub-5% claim needs them.

## neal-2015-superaccumulators

```yaml
title: Fast exact summation using small and large superaccumulators
authors: Radford M. Neal
year: 2015
venue: arXiv preprint (cs.NA)
arxiv: 1505.05571
record: arxiv:1505.05571
fulltext: https://arxiv.org/abs/1505.05571 (v1, 21 May 2015)
local: /home/tux/graphlab/papers/numerics/2015-neal-superaccumulators.pdf sha256:f054865c6dd939e8df090346754fff46091606c560578b2949bbb02208a0995f
read: full
read_parts: [abstract, §1–8 all text, Fig. 3–4 (code), Fig. 5–11 (plots; only numbers stated in the text are quoted), conclusion on parallel use]
retrieved: 2026-11-30
area: r7-trust
cites: [collange-2015-exblas]
cited_by: []
```

**Problem and contract.** Sum n binary64 values exactly and round once to nearest (ties to
even). The result does not depend on the order or the split. Serial C code; Inf and NaN are
kept in side fields. Not a dot product of exact products.

**How it works.** Small superaccumulator (§3, Fig. 2–3): 67 signed 64-bit chunks; chunk i
holds bits from 32·i; chunks overlap by 32 bits. An add splits the 53-bit mantissa by the
low 5 exponent bits and adds a 32-bit piece to chunk i and the rest (≤ 52 bits) to chunk
i+1: two chunk updates and one branch on the sign. Because a chunk can receive up to
2^52 per add, carries must be propagated every 2,047 adds. Naive count: about 19 ops per
add vs 2 for a float add. Large superaccumulator (§4, Fig. 4): 4,096 uint64 chunks, one per
(sign, exponent) pair, plus 4,096 16-bit counts (8 KiB) and "used" bit masks. An add is
one shift, one count decrement and one 64-bit integer add of the raw bits (about 8 ops);
after 4,096 adds to one chunk it is flushed into the small accumulator. Chunks are zeroed
only on first use. Merge of two accumulators (§8): "a straightforward operation that would
take time comparable to that for producing the final rounded result".

**Results, with their conditions.** Serial only, 16 systems (Intel, AMD, ARM, SPARC,
2000–2013), best of several gcc/clang versions per method, n = 10..10^7, 10^9 terms
in total per point, data U1·exp(30·U2) with a mirrored negative half (exact sum 0).
- Large method is "less than a factor of two slower" than simple ordered summation for
  n ≥ 10^4 on 64-bit x86; about 3× slower than an unrolled two-accumulator sum (§7, §8).
- Large beats small above about 1,000 terms; large is about 2× faster than small on big
  arrays (§4, §7).
- Fixed cost of the small accumulator (zero 67 chunks, final scan) ≈ 12.5 adds (§7, from
  the 10- vs 100-term time ratio of about 2).
- Xeon E3-1230 v2, n = 10^7: 1.16 ns/term with the large method, 3.7× the memory-bandwidth
  limit of 0.3125 ns/term; so about 4 cores would saturate memory (§8, estimate, not run).
- Random permutation (mixed signs) slowed the small method on some recent CPUs: the sign
  branch mispredicts (§7). Exact sum faster than Kahan above about 1,000 terms.
Not measured: any parallel run, merge cost, short sums inside a larger kernel.

**Limits.** Old CPUs and compilers; only plots, no tables; one data distribution; the
parallel claim is an extrapolation. Dot products were slower than hoped (Fig. 10–11).

**Takeaways for Everygraph.**
1. Our `ExactSum` (crates/everygraph-core/src/exact_sum.rs) is a variant of the small
   accumulator: 68 digits of 32 bits in i64, the mantissa shifted into a u128 and added
   to 3 digits, carry every 2^30 adds, 544 B of digits. Neal's split puts up to 52 bits
   in one chunk and so carries 500,000× more often; ours trades one extra digit update per
   add for almost no carry passes. Same class of cost: a few integer ops plus one branch.
2. The measured pain is the fixed cost, not the per-add cost: pagerank.rs l. 304–305
   says one `ExactSum` per reduction block cost 4% on orkut (PR #339), so it now keeps one
   per worker. Neal's remedy (§8): track which chunks are used. Cheapest change: keep
   the lowest and highest touched digit, and carry, merge and round only that range. PageRank
   ranks in [2^-40, 1] touch about 3–4 of 68 digits. Test: per-block accumulators again,
   A/B on orkut (interleaved), target < 1% instead of 4%; bits must not change.
3. Branch-free sign (Neal §8: shift right to all-0/all-1, XOR) removes the mispredict on
   mixed-sign inputs (residuals, modularity deltas). Micro-benchmark on random-sign data.
4. Large superaccumulator: about 2× faster per add but 40 KiB per accumulator; worth it only
   for long single sums (> 10^4 adds per accumulator). Our global scalars add one value
   per node per iteration and merge per worker: not the bottleneck today. Do not adopt.
Licence: the paper's xsum C code is MIT (author's repository, not read here).

**Safe claims and do-not-claim.** Safe: "exact summation in software costs less than
2× ordered summation on large serial arrays (Neal 2015, 2007–2013 x86)". Do not claim it
is "as fast as a float sum", nor that it scales to memory bandwidth in parallel (estimated).

**Citation leads.** Zhu and Hayes 2010 TOMS (iFastSum, OnlineExact); Collange et al.
2015a,b (ExBLAS); Chohra, Langlois, Parello 2015 SCAN ("Efficiency of reproducible level 1
BLAS"); Kulisch and Miranker 1984; the xsum package (github.com/radfordneal/xsum).

**Decision proposed.** adopt (already adopted in form) + experiment: used-range tracking
and branch-free sign in `ExactSum`, to bring the per-block cost under 1%.

## nguyen-2014-dig

```yaml
title: Deterministic Galois: On-demand, Portable and Parameterless
authors: Donald Nguyen, Andrew Lenharth, Keshav Pingali
year: 2014
venue: ASPLOS '14, 499–512
doi: 10.1145/2541940.2541964
record: openalex:W2171322121
fulltext: local copy (kernels review)
local: /home/tux/graphlab/papers/kernels/2014-nguyen-deterministic-galois.pdf sha256:29e27d31fc59b359dfea8becd52881783bd0e5afa01dcdda7f182a8b8efe3d3a
read: full
read_parts: [§1–7, Fig. 1–3 (pseudocode), Fig. 4–5, Fig. 7–12 (numbers stated in text and Fig. 9–10 tables)]
retrieved: 2026-11-30
area: r7-trust
cites: [blelloch-2012-internal, bocchino-2009-default]
cited_by: []
```

**Problem and contract.** Run a non-deterministic Galois program (unordered task pool,
cautious tasks with neighbourhoods) deterministically on demand. Three requirements:
on-demand (switch by a flag), portable (output independent of thread count and machine),
parameterless (tuning knobs must not change the output).

**How it works.** DIG scheduling (§3, Fig. 2–3): rounds. Each round takes a window (a
prefix) of tasks sorted by a deterministic id; inspect phase: every task writes its id
as a max-mark on all locations of its neighbourhood; select phase: a task whose marks all
hold its id is in the independent set and executes; others go back to the next round.
New tasks get ids (parent id, k-th child) and are sorted. The window size adapts from
the commit ratio of the previous round (shrink below a target, double above it): a
function of counts only, so it is thread-independent (§3.2). Continuation optimization:
keep the inspect-phase state and resume instead of re-executing (§3.3).

**Results, with their conditions.** Machines: m4x10 (4× ten-core Xeon E7-4860, 40 thr),
m4x6, numa8x4. Apps: bfs, dmr, dt, mis, pfp; PBBS and Lonestar inputs (bfs/mis: random
graph 10^7 nodes, 5 neighbours each). At the maximum thread count (§5):
- non-deterministic Galois (g-n) median 4.2× faster than DIG-deterministic (g-d);
- g-n 2.4× faster than handwritten deterministic PBBS; g-d at 0.62× of PBBS (0.70×
  without mis) (Fig. 9);
- Fig. 9, m4x10 at max threads (time_PBBS / time_var): bfs g-n 1.64, g-d 0.37; mis g-n
  0.59, g-d 0.14; dmr g-n 2.90, g-d 0.70;
- continuation optimization: median 1.14× (Fig. 10);
- CoreDet (instruction-count determinism) median 3.7× slowdown, 1.3–55× (§5.2).
- Cause (§5.4): DRAM accesses explain the efficiency loss (β = 0.35, R² = 0.72, 110
  points); non-deterministic code exploits intra-task locality (no inspect/execute
  split) and input locality (Fig. 12: on a space-filling-curve-ordered mesh g-n far
  outperforms g-d and PBBS; on a randomized input PBBS is slightly faster than g-n).
- Abort ratio of g-n ≈ 0 even at 40 threads; deterministic variants abort more because a
  round inspects more tasks than there are threads (§5.1).

**Limits.** Fine-grain irregular apps only; no community detection or label
propagation; maximal matching excluded "because of its similarity to" MIS. The authors
note their conclusion differs from Blelloch et al. 2012 because of algorithm mismatch.

**Takeaways for Everygraph (question 2: why 2.4–3.0× and the plateau at 8 threads).**
1. Their diagnosis predicts ours: a deterministic round structure separates decide and
   commit in time and ignores input locality. Our sub-rounds draw nodes in random groups
   of 16 at level 0 (level.rs ROUND_SHIFT = 4), so consecutive ids, which the stored
   order makes neighbours, are spread over sub-rounds. Test: perf stat LLC/DRAM misses,
   det vs fast mode, lj at 8 and 16 threads; if misses explain the gap (as R² = 0.72
   here), try larger groups (ROUND_SHIFT 6–8) or sub-rounds as contiguous id ranges
   drawn per round, then check modularity across seeds 0–4.
2. Adaptive window from the commit ratio is a deterministic, parameterless way to size
   rounds. Our count is clamp(next_pow2(n_level/65,536), 4, 1,024): 64–128 sub-rounds per sweep
   on lj/orkut (arithmetic from node counts), each ending in a barrier. A rule driven by
   the previous sweep's move count is deterministic too (counts do not depend on threads).
3. Expect a floor: even hand-tuned deterministic code (PBBS) was 2.4× slower than
   non-deterministic Galois here. A target of ≤ 1.5× (issue #18) is ambitious; this
   paper is evidence for keeping `fast` as an explicit opt-in (ADR 0014).

**Safe claims and do-not-claim.** Safe: "on fine-grain irregular kernels, deterministic
scheduling cost a median 4.2× vs non-deterministic Galois, mostly through lost locality
(Nguyen et al. 2014)". Do not apply 4.2× to Leiden directly; different workload.

**Citation leads.** Kulkarni et al. (Galois, optimistic parallelism); Devietti et al.
DMP; Olszewski et al. Kendo; Bergan et al. CoreDet; Hassaan et al. on ordered algorithms
(Kinetic Dependence Graphs, 2015, title not verified).

**Decision proposed.** experiment: locality test of det Leiden (misses, ROUND_SHIFT,
round sizing by commit ratio).

**Round 2 (2026-11-30), qualification.** r3-communities (synthesis § 2.5) notes that
Mt-KaHyPar's deterministic clustering splits vertices into random sub-rounds, which
scatters memory access as much as ours, yet costs only 1.16–1.24× (krause-2025-detjet
§ 7.2). So lost locality alone does not explain our 2.4–3.0×. The DIG result stays valid
for generic deterministic scheduling; for Leiden, the per-sub-round fixed costs are the
first suspect, and the LLC/DRAM miss counts become a side measure in r3's E1.

## ohm-2020-backstabber

```yaml
title: "Backstabber's Knife Collection: A Review of Open Source Software Supply Chain Attacks"
authors: Marc Ohm, Henrik Plate, Arnold Sykosch, Michael Meier
year: 2020
venue: DIMVA 2020
doi: 10.1007/978-3-030-52683-2_2
arxiv: 2005.09535
record: arxiv:2005.09535
fulltext: https://arxiv.org/pdf/2005.09535
local: /home/tux/graphlab/papers/r7-trust/2020-ohm-backstabber.pdf sha256:a4e53919a17daaf96f456b13f66993f9913e9c7d45247fd5b0dafae4bf09b2fe
read: partial
read_parts: [abstract, §1, §3 (attack tree), §4 dataset, §5 findings (Fig. 5–7)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [ladisa-2023-supply-chain]
```

**Problem and contract.** What do real malicious packages do, and how are they injected?
174 malicious packages (npm, PyPI, RubyGems) used in real attacks, 2015–2019.

**Results, with their conditions.** On average a malicious package was available 209 days
before it was reported (median 67, max 1,216; Fig. 5). 56% trigger at install time
(install scripts), 43% at run time; RubyGems has no install hooks, so all of its cases run
at run time (Fig. 6). Typosquatting and account takeover are the common injections.

**Limits.** Interpreted ecosystems; no Cargo cases in the dataset.

**Takeaways for Everygraph.** Cargo's install-time equivalent is build scripts and
procedural macros, which run at build time; we have 50 and 13 of them among 216
third-party packages (see ladisa-2023-supply-chain). The months-long exposure supports
pinning with deliberate updates (our `Cargo.lock` and SHA-pinned actions) over
always-latest. Nothing new to build now.

**Safe claims and do-not-claim.** Safe: "in that dataset, most malicious packages acted at
install time and stayed available for months." Do not transfer the percentages to Cargo.

**Citation leads.** Ladisa et al. 2023; Zahan et al. (npm weak links, ICSE-SEIP 2022);
RustSec advisories of malicious crates (e.g. `rustdecimal`, 2022) — not read.

**Decision proposed.** monitor.

## papadopoulos-2019-principles

```yaml
title: Methodological principles for reproducible performance evaluation in cloud computing
authors: Alessandro Vittorio Papadopoulos, Laurens Versluis, Andre Bauer, Nikolas Herbst, Joakim von Kistowski, Ahmed Ali-Eldin, Cristina L. Abad, Jose Nelson Amaral, Petr Tuma, Alexandru Iosup
year: 2019
venue: IEEE Transactions on Software Engineering 47(8), pp. 1528-1543 (issue 2021; early access 2019)
doi: 10.1109/TSE.2019.2927908
record: crossref:10.1109/TSE.2019.2927908 (s2:fe6a43a5eaf71bcf33d213a21bca4d0766e5056a)
fulltext: https://www.es.mdu.se/pdf_publications/5558.pdf (author preprint, 16 pages)
local: /home/tux/graphlab/papers/r7-trust/2019-papadopoulos-principles.pdf sha256:418104c4e6ddae029d71c2a07ba2e8315d55e72d9faf957b39dafe7d4d8fbbbf
read: partial
read_parts: [abstract, §1, §2.3 principles P1-P8 with violation examples, §2.4, §4.1 and §4.3 (literature review results, Fig. 5 text); §3 SPEC Cloud IaaS use case skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [hoefler-2015-benchmarking, abedi-2017-rmit]
cited_by: []
```

**Problem and contract.** A SPEC RG Cloud group consensus: eight minimal principles for
cloud performance experiments, a check against SPEC Cloud IaaS 2018, and a systematic
review of 98 cloud papers (2012-2017, top venues, two reviewers each).

**How it works.** P1 repeated experiments: identify sources of variability, decide the
repetitions, quantify confidence. P2 workload and configuration coverage (possibly
randomized). P3 experimental setup description. P4 open artifact (versioned, time-stamped).
P5 probabilistic result description (distribution, aggregate, variation, confidence; box,
violin, ECDF plots; tails). P6 statistical evaluation of claims. P7 units. P8 cost
(model, accounted resource use, charged cost).

**Results, with their conditions.** § 4.3, Fig. 5: more than two-thirds of papers run no
repeated experiments or long runs and only 21% do both (P1); < 47% cover multiple
configurations (P2); > 52% fully describe the setup (P3); > 70% release neither code nor
data (P4); > 63% report no variance (P5); P6 absent in > 90%; P7 met by > 85%; P8 absent in
> 63%.

**Limits.** Cloud-specific (P8 cost); principles are minimal and partly generic; no
experiment shows that following them changes conclusions; inter-reviewer kappa was low
for some principles (§ 4.2, explained by skewed classes).

**Takeaways for Everygraph.**
1. A checklist for the public benchmark page (m8-03): our harness already gives P1 (n = 6,
   intervals), P3 (fingerprint, spec hash), P4 (specs and result files in the repo), P5
   (median + rank CI), P7. Missing: P5 tails and spread plots for multi-modal cases; P2
   "randomized configurations" (we fix graphs and thread counts; see Mytkowicz setup
   randomization); P8 maps to our resource view (m9-17: energy, memory over time).
2. Use it as the reviewer-facing structure of the methods page: one paragraph per P1-P8.
   Cost: docs only.

**Safe claims and do-not-claim.** Safe: "our method page follows the eight SPEC RG
principles (Papadopoulos et al. 2019)". Do not claim it is a validated standard; it is a
consensus list.

**Citation leads.** DataMill (randomized environments, ref [46]); Iosup et al. on cloud
benchmarking challenges; SPEC Cloud IaaS 2018; Folkerts et al. (cloud benchmarking).

**Decision proposed.** adopt as the outline of the m8-03 methods page.

## perron-2020-starling

```yaml
title: "Starling: A Scalable Query Engine on Cloud Functions"
authors: Matthew Perron, Raul Castro Fernandez, David DeWitt, Samuel Madden
year: 2020
venue: ACM SIGMOD 2020, pp. 131–141
doi: 10.1145/3318464.3380609
arxiv: 1911.11727
record: crossref:10.1145/3318464.3380609 (doi.org content negotiation)
fulltext: https://arxiv.org/pdf/1911.11727 (v1)
local: /home/tux/graphlab/papers/r7-trust/2020-perron-starling.pdf sha256:a0dd40436c85e4888fe326b318aa9edc5eb6ecd1aa4aeed4f472e4126b239b7b
read: partial
read_parts: [abstract, §3 storage pricing, §6.1 set-up, §6.2 cost of operation, cost-per-query paragraph]
retrieved: 2026-11-30
area: r7-trust
cites: [tan-2019-clouddbms]
cited_by: [leis-2021-costoptimal]
```

**Problem and contract.** A SQL engine on AWS Lambda over S3 data, paid per query, against
provisioned Redshift and Presto and the per-scan Athena. TPC-H SF 1000 in ORC (§6.1).

**How it works (cost).** Daily cost as a function of queries per hour, using the geometric
mean query time; provisioned clusters have a fixed daily cost, Starling pays Lambda time,
S3 requests and an $8/day coordinator (§6.2, Fig. 7). Cost per query against query
inter-arrival time (Fig. 10). Median of three executions per query (§6.1).

**Results, with their conditions.** Redshift with local data becomes cheaper than Starling
at about 60 queries per hour; Presto-16 at about 120; above 153 per hour only Starling keeps
up (§6.2). Provisioned systems' cost per query rises fast as queries become rarer.

**Limits.** I did not read the Lambda price model in detail; Lambda bills memory × time
(GB-s), but the paper does not name a GB-s metric in what I read. 2019 prices.

**Takeaways for Everygraph.** m9-17: plot cost per run against runs per map build (or per
day): the build is a fixed cost, the kernel a variable cost; the break-even point is the
number that helps a user choose between "keep a map" and "recompute". Cheap test: compute
it for one kernel from existing T_l and T_p rows.

**Safe claims and do-not-claim.** Safe: "per-query cost depends on query rate; fixed and
variable cost cross (Perron et al. 2020)". Do not claim it defines GB-s as a metric.

**Citation leads.** Lambada (Müller, Marroquín, Alonso, SIGMOD 2020, arXiv 1912.00937);
Cackle (Perron et al.) on elastic pools.

**Decision proposed.** experiment (break-even plot in m9-17).

## petrovic-2022-mutation

```yaml
title: "Practical Mutation Testing at Scale: A View from Google"
authors: Goran Petrović, Marko Ivanković, Gordon Fraser, René Just
year: 2022
venue: IEEE TSE 48(10), 3900-3912 (online 2021; arXiv 2102.11378)
doi: 10.1109/TSE.2021.3107634
record: crossref:10.1109/TSE.2021.3107634 (Crossref year 2022; the brief and sota-testing.md call it 2021)
fulltext: https://arxiv.org/abs/2102.11378 (v2, Feb 2021; local copy from the earlier review)
local: /home/tux/graphlab/papers/testing/2021-petrovic-mutation-google.pdf sha256:a9bdf44159a7b8a6f4b77d7e347650e52d9915bf68f765ff5333f7feee56a081
read: partial
read_parts: [abstract, §1, §2 (system), §3 (arid nodes, Table 2), §4 (selection), §5 RQ1-RQ4]
retrieved: 2026-11-30
area: r7-trust
cites: [just-2014-mutants]
cited_by: [goldstein-2024-pbt]
```

**Problem and contract.** Make mutation testing usable at Google scale: code review of
changelists, five operators (AOR, LCR, ROR, UOI, SBR), surviving mutants shown to the author
as review comments. Goal: few, actionable mutants - not a mutation score.

**How it works.** (1) Mutate only changed, covered lines (§2). (2) Do not mutate *arid* AST
nodes: an expert function with "more than a hundred rules" learned from "Not useful" feedback
(logging, caches, capacity arguments, time) plus a recursive rule over children (Eq. 1,
Table 2, §3). (3) At most one mutant per line, operator chosen by historical survival and
productivity in similar AST contexts (§4). "Productive" = developer clicked "Please fix";
"unproductive" = clicked "Not useful"; mutants without feedback are excluded (§5).

**Results, with their conditions.** Data from more than 24,000 developers, more than 1,000
projects, six years (abstract, §1).
- Median 7 mutants per changelist with suppression and one-per-line, against 820 with all
  operators (RQ1, §5.2; interquartile 3-19 vs 460-1,734).
- Productivity rose from about 15% to 80% with the three main suppression heuristics, then to
  89% (§3.2.5); 82% of surfaced mutants *with feedback* were marked productive (§5).
- Survival differs by operator (LCR nearly twice UOI) (RQ2); ROR 84.1% vs UOI 74.5%
  productive; Java 87.2% vs Python 70.6% (RQ3); context-based selection beats random (RQ4).

**Limits.** Productivity is self-reported clicks on the mutants that received feedback - a
selection bias the paper states but does not size. No link to real faults in this paper (it
cites just-2014-mutants for that). The arid rules are Google-specific and partly unsound by
design ("unsound heuristics", §3.2.5).

**Takeaways for Everygraph.**
1. *Our setup already follows it.* `.github/workflows/mutants.yml` runs `--in-diff` mutants on
   changed lines, 4 shards × 10 min, advisory; `.cargo/mutants.toml` marks Display/Debug and
   progress output arid and *keeps* capacity mutants (`skip_calls_defaults = false`), inverting
   Google's capacity rule on purpose for the memory promise. Level with the paper; nothing to
   adopt beyond what exists.
2. *Missing: a feedback loop.* Google's 15% → 89% came from recording "not useful" verdicts and
   turning them into rules. Add a short `tools/mutants-arid.md` (or comments in
   `mutants.toml`) where each new exclusion cites the PR whose mutants were judged not useful.
   Cost: process only.
3. *One mutant per line.* cargo-mutants generates all operators per line; for big diffs that
   blows the 10-minute box. If boxes time out often, sample one mutant per line (I know of no
   cargo-mutants option for this - not checked; a wrapper in `tools/mutants.sh` could filter
   `--list` output). Measure first: count timeouts over the last 20 PRs.
4. Do not report a per-PR mutation *score*; Google does not either.

**Safe claims and do-not-claim.** Safe: "diff-based mutation with suppression rules brought
Google to a median of 7 mutants per change, 82% judged productive by developers who gave
feedback". Do not claim this shows mutants find real bugs at Google, or that 89% generalises.

**Citation leads.** Petrović & Ivanković, "State of mutation testing at Google" (ICSE-SEIP
2018) [12]; "Does mutation testing improve testing practices?" (arXiv 2103.07189, seen in an
arXiv search, not read; venue not checked); cargo-mutants book (`in-diff.md`).

**Decision proposed.** monitor (we are level); adopt the arid-rule log.

## petsios-2017-slowfuzz

```yaml
title: "SlowFuzz: Automated Domain-Independent Detection of Algorithmic Complexity Vulnerabilities"
authors: Theofilos Petsios, Jason Zhao, Angelos D. Keromytis, Suman Jana
year: 2017
venue: CCS 2017
doi: 10.1145/3133956.3134073
arxiv: 1708.08437
record: crossref:10.1145/3133956.3134073
fulltext: https://arxiv.org/abs/1708.08437 (copy taken by the earlier review)
local: /home/tux/graphlab/papers/testing/2017-petsios-slowfuzz.pdf sha256:43a9e97732155ccf8ba97bf3b7d99f443504daec61de713da229120711e1e622
read: full
read_parts: [abstract, §1–2 (problem, threat model, motivating example), §3 (fitness, mutation priority), §4 (implementation on libFuzzer: SanitizerCoverage 8-bit edge counters), §5.1–5.6 (Table 1, bzip2, regexes, hash tables, Fig. 10), §6–8; related work skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Problem and contract.** Evolutionary fuzzing that keeps inputs which raise the
executed-instruction count (libFuzzer, SanitizerCoverage 8-bit edge counters), to find
algorithmic-complexity bugs without domain knowledge.

**How it works.** Fitness = edge-count total; mutation operators and offsets chosen by
past success (ε = 0.5). Inputs of fixed size; one core.

**Results, with their conditions.** Table 1: bzip2 decompression about 300× slowdown;
insertion sort 41.59×; PCRE regexes with super-linear matching; PHP hash collisions. In
bzip2 a two-byte change made `BZ2_bzDecompress` be called 4845 times instead of once,
at the same input size (§5.5). §5.6, Fig. 10 (OpenBSD qsort, 64-byte inputs, 1 M
generations, 100 runs): coverage-only guidance reached 23.41% slowdown; **CPU-clock-time
fitness degraded from noise and never passed 23%**; edge counters reached 3.3×.

**Limits.** Small fixed-size inputs; bucketed counters are coarse (the authors' own
note); time measured with perf over 10 iterations only for the figure.

**Takeaways for Everygraph.** Decompressors have cost amplification per input byte, not
only memory amplification: bound work per decoded byte and per compressed byte in the
text reader (see fifield-2019-zipbomb, takeaway 2). Any hang or slowness oracle in tests
must be a deterministic count, never wall time (Fig. 10). Cheapest test: in the text fuzz
target, assert decoded bytes ≤ a stated ratio × compressed bytes, or else that the reader
reports progress in decoded bytes so a budget can stop it.

**Safe claims and do-not-claim.** Safe: "wall-clock fitness stalled at 23% where
instruction counts reached 3.3× (SlowFuzz Fig. 10)". Do not generalize 300× to other
decompressors.

**Citation leads.** PerfFuzz; Singularity; HotFuzz; Crosby & Wallach 2003 (hash DoS).

**Decision proposed.** adopt the "counts, not time" rule; no tool adoption.

**Round 2 (2026-11-30), full read.** §2.1: SlowFuzz maximizes "the number of executed
instructions or CPU usage", and its experiments count instructions with perf; §4: built
in 550 lines on libFuzzer, using SanitizerCoverage edge counters as a cheap resource
proxy. It confirms the card: resource-guided fuzzing needs a deterministic resource
count; nothing read changes T5.

## pillai-2014-alice

```yaml
title: "All File Systems Are Not Created Equal: On the Complexity of Crafting Crash-Consistent Applications"
authors: Thanumalayan Sankaranarayana Pillai, Vijay Chidambaram, Ramnatthan Alagappan, Samer Al-Kiswany, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau
year: 2014
venue: OSDI 2014 (11th USENIX Symposium on Operating Systems Design and Implementation)
doi: none (USENIX open access; https://www.usenix.org/conference/osdi14/technical-sessions/presentation/pillai)
record: s2:69879ca2ae33e5e10855f48ab0fa6c4e17ca3770 (DBLP conf/osdi/PillaiCAAAA14)
fulltext: USENIX open PDF (copy taken by the earlier review)
local: /home/tux/graphlab/papers/testing/2014-pillai-alice.pdf sha256:44dd92938871b09d3233a09ca1234313e920c451863eb85e5cc719b61ccfc18b
read: partial
read_parts: [abstract, §1, §2.2 (Table 1 persistence properties), §3.2 (APM micro-ops, Table 2), §4.2–4.4 (protocols, Table 3, common patterns)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [bornholt-2016-ferrite, mohan-2018-crashmonkey]
```

**Problem and contract.** Which crash states can an application's update protocol reach
on real file systems, and which of them break it? BOB measures persistence properties
of 16 configurations of 6 Linux file systems; ALICE records an application's system
calls and enumerates crash states under an Abstract Persistence Model (APM).

**How it works.** §3.2: logical operations are split into micro-ops: write block (with
special "zeroes" and "random" contents — an allocated but unwritten block holds garbage),
change file size, create/delete directory entry, stdout. The APM states which micro-ops
are atomic and which may reach disk before which. ALICE builds every state allowed,
runs the application's checker, and maps failures to static source lines.

**Results, with their conditions.** 11 applications (LevelDB 1.10/1.15, LMDB, GDBM,
HSQLDB, SQLite, PostgreSQL, Git, Mercurial, HDFS, ZooKeeper, VMware Player). §4.3: 60
static vulnerabilities (156 dynamic), more than 4000 failing crash states; seven
applications lose data, two return silent errors. §4.4.2: three applications need
appends to be **content-atomic** (appended region with garbage breaks them; zeros
instead of garbage still break them). LMDB, PostgreSQL, ZooKeeper need small (< 200 B)
overwrites to be atomic; LMDB's 106-byte meta-page update (§4.2.1). §4.4.4: seven
applications lose durability; six need `fsync` on **directories**; "safe file flush"
(an fsynced file's directory entry persisted too) is assumed by three. Intro: for 7 of
11, durability users expect is not met, "often due to directory operations not being
flushed".

**Limits.** Default APM is weak on purpose (finds the most); some states may not occur
on a given file system (§4.5 checks that). Single machine, Linux 2014.

**Takeaways for Everygraph.**
1. Our `.eg` model is level with ALICE's single-file APM and stronger in one place:
   unsynced writes may land as garbage (`Fate::Garbage`, `tests/container.rs`
   l. 837–890) and the header block is hashed, so we do not need LMDB's atomic small
   overwrite. A set_len that grows the file is modelled as zeros, but every byte up to
   the TOC's end is then written by a write whose fate may be Garbage, so the ALICE
   "size persisted, data garbage" state is covered.
2. Not covered: anything with the **directory**. `everygraph_io::persist`
   (`sink.rs` l. 499–511) renames and fsyncs the destination's parent; the only test is
   functional (`io/tests/container.rs` l. 148–157). Missing: an ALICE-style model test
   of the multi-file protocols — ingest (`NAME.eg.partial` → `NAME.eg`), compaction in
   place, and the m2-13 scratch directory with `manifest.json` "rewritten atomically at
   each phase boundary" (ux-contract R-5). Resume manifests are **not built yet** (no
   manifest code in `crates/`), so this is the moment to write the model: record create,
   write, set_len, fsync(file), mkdir, rename, unlink, fsync(dir); enumerate states with
   un-fsynced directory operations lost and un-fsynced appends as garbage; check that a
   resume uses only phases whose files and manifest entry are both durable.
3. The scratch directory itself is created by `mkdir`; its own entry in the parent needs
   a parent fsync before any phase is "done" — ALICE's most common durability hole.
Cost: ~200 lines of test, a sink and a directory model in memory. Risk: none.

**Safe claims and do-not-claim.** Safe: "unflushed directory operations are the most
common durability hole in real update protocols (ALICE, 6 of 11 apps need directory
fsyncs)". Do not claim our files are "crash-safe on every file system"; say "tested
against an ALICE-like model".

**Citation leads.** Chidambaram et al. "Optimistic crash consistency" (SOSP 2013);
Pillai et al. CCFS (FAST 2017); Zheng et al. "Torturing databases" (OSDI 2014);
Ferrite; ext4 `auto_da_alloc`.

**Decision proposed.** adopt: write the directory/multi-file model test before m2-13
lands; keep the single-file model as is.

## raasveldt-2018-fair

```yaml
title: "Fair benchmarking considered difficult: common pitfalls in database performance testing"
authors: Mark Raasveldt, Pedro Holanda, Tim Gubner, Hannes Muehleisen
year: 2018
venue: DBTest '18 (Workshop on Testing Database Systems, with SIGMOD/PODS), pp. 1-6
doi: 10.1145/3209950.3209955
record: crossref:10.1145/3209950.3209955 (s2:754f189ccdcf2b2bed853daebbd58d214c605e1f)
fulltext: https://ir.cwi.nl/pub/27862/27862.pdf (open copy per S2)
local: /home/tux/graphlab/papers/measurement/2018-raasveldt-fair-benchmarking.pdf sha256:61bcd5efe39428c445e61da5cd413c37b55072c230ff34a071a4a01b3c6eae49
read: full
read_parts: [§1-4, pitfalls §3.1-3.8, Fig. 1-3 described in text, Appendix A checklist]
retrieved: 2026-11-30
area: r7-trust
cites: [hoefler-2015-benchmarking, vanderkouwe-2018-crimes]
cited_by: []
```

**Problem and contract.** Common ways in which DBMS speed comparisons become unfair, each
shown with a mock experiment, and a checklist (App. A). Setup: i7-2600K, Fedora 26,
kernel 4.14, GCC 7.3.1; MariaDB, MonetDB, SQLite, PostgreSQL; one thread per system;
median with nonparametric quantile-based 95% CIs (§ 3 setup).

**How it works.** Pitfalls (§ 3): 3.1 non-reproducibility (closed data, "DeWitt clause");
3.2 failure to optimize (debug builds and compiler flags, default configuration - Fig. 2
shows large effects of an unoptimized MonetDB build and of PostgreSQL settings); 3.3
apples vs oranges (a stand-alone program without overflow checks, transactions or
parsing vs a full system); 3.4 overly-specific tuning to a benchmark; 3.5 cold vs hot runs;
3.6 cold vs warm (OS page cache: stop server, drop caches, restart, time one query);
3.7 ignoring preprocessing time (index creation, loading); 3.8 incorrect code (verify
results against a reference).

**Results, with their conditions.** Illustrations, not a survey; the effect sizes come from
their own mock runs (figures; magnitudes not copied here because the numeric labels are not
legible in the text extract). It cites van der Kouwe's 50-paper survey ("various issues
found in 96% of papers").

**Limits.** Short workshop paper; DBMS focus; no statistics on how often each pitfall
changes a published conclusion.

**Takeaways for Everygraph.** Fairness pitfalls our plan still risks (m3-26, m8-03,
bench/README.md "Comparison runners"):
1. 3.2 failure to optimize: references are built without `-march=native` and the native
   variant exists but no case runs it (m3-26 progress). Run both, or state the gap in every
   table. Get maintainer review of each tool's configuration (already planned in m8-03).
2. 3.3 apples vs oranges: Python-wrapped tools (igraph, NetworKit, rustworkx) include
   interpreter and conversion work; we time "the tool's call alone" - say so per row.
   GFQL has no shortest path; rustworkx 2-hop is a Python loop (README already says so).
3. 3.4 overly-specific tuning: our defaults (chunk sizes, thread counts) were tuned on
   lj/orkut/Friendster, the same graphs we report. Add at least one held-out graph per
   family (road, web) that was not used for tuning.
4. 3.5/3.6 cold vs hot: the harness separates warm and cold cases and evicts private copies
   (no drop_caches). Keep cold and hot tables separate in public reports.
5. 3.7 preprocessing: report `.eg` build time next to kernel time for us and the tools'
   load and relabelling time for them (T_l, T_p, T_m of the earlier review's protocol).
6. 3.8 incorrect code: `runners/run.py validate` covers this - keep it mandatory.

**Safe claims and do-not-claim.** Safe: "we follow Raasveldt et al.'s fair-benchmarking
checklist (DBTest 2018), items ...". Do not claim fairness without maintainer sign-off.

**Citation leads.** Gray (ed.), The Benchmark Handbook (O'Neil's checklist, ch. 5);
DeWitt clause discussions; DuckDB/MonetDB benchmarking notes.

**Decision proposed.** adopt the checklist in m8-03; add a held-out tuning-free graph.

## raffin-2024-rapl-software

```yaml
title: "Dissecting the software-based measurement of CPU energy consumption: a comparative analysis"
authors: Guillaume Raffin, Denis Trystram
year: 2024
venue: IEEE TPDS (2025); preprint arXiv 2401.15985 v2
arxiv: 2401.15985
record: arxiv:2401.15985 (v2, 19 Jul 2024); journal version not checked
fulltext: https://arxiv.org/pdf/2401.15985
local: /home/tux/graphlab/papers/r7-trust/2024-raffin-energy-software.pdf sha256:edb91ab13323be7533e5dd9ecb2771698e6b130d156667f4be2081fd0b138c25
read: full
read_parts: [§I–VII all read (round 2, 2026-11-30: §III-A domain figure, §IV minimal tool and overflow correction, §VI-A–C protocol and results added)]
retrieved: 2026-11-30
area: r7-trust
cites: [lipp-2021-platypus]
cited_by: []
```

**Problem and contract.** Four ways to read RAPL on Linux (raw MSR, powercap sysfs,
perf-events in user space, perf-events through eBPF): how they work, what they cost, and
the mistakes tools make with them. Intel and AMD servers.

**How it works.** A minimal reference tool per mechanism; NAS parallel benchmarks with and
without measurement at 1–1000 Hz; overhead on time and energy; statistical comparison.

**Results, with their conditions.** **AMD Zen 1 to Zen 4 expose only the package and core
domains** — no DRAM domain (§ III-A). Energy counters overflow (Intel: about 60 s under heavy
load) with no signal; many tools mishandled it (§ III-B). All four mechanisms had a small
or negligible effect on running time of fully loaded parallel benchmarks, even at 1000 Hz;
simplified Scaphandre and CodeCarbon cost at least 3% and 0.5% at 10 Hz (§ VI-D). High
sampling rates raise idle energy by keeping the CPU out of low-power states.

**Limits.** Accuracy of RAPL itself not re-measured (they rely on earlier validations,
which for AMD say the values are modelled; see Schöne et al. 2021). Two processor models.

**Takeaways for Everygraph.**
1. On this host (Zen 4) energy can only be package and core, not DRAM, and AMD's values are
   modelled. For m9-17: report energy only as "RAPL package energy, modelled, AMD Zen 4",
   never as total machine energy. Read at start and end of a repetition and handle
   wrap-around; a repetition longer than the wrap time needs periodic reads.
2. Prefer CPU-seconds and memory integrated over time (GiB·s), which the harness can count
   exactly from the cgroup, as the default efficiency metrics; energy is an extra column
   where available.
Cost: one reader in `everygraph-bench` (perf-events `power/energy-pkg/` or powercap),
after the owner grants access (lipp-2021-platypus).

**Safe claims and do-not-claim.** Safe: "reading RAPL barely perturbs loaded parallel
programs; Zen 1–4 report only package and core energy." Do not present RAPL numbers on AMD
as measured wall-socket energy.

**Citation leads.** Schöne et al. 2021 (Zen 2); Khan et al. 2018; Hackenberg et al. 2013/2015
(RAPL accuracy on Intel); Desrochers et al. 2016 (DRAM RAPL).

**Decision proposed.** defer (needs owner access); adopt CPU-seconds and GiB·s now.

**Round 2 (2026-11-30), full read.** §III-A confirms "AMD’s microarchitectures Zen 1 to
Zen 4 only support the package and core domains" (no DRAM domain). §VI: on a 2× EPYC 7702
server only the package domain was available through every mechanism; at 10 Hz or less
the measurement costs nothing measurable on the NAS benchmarks; at 1000 Hz the idle AMD
server drew 2.7–3.3 W more. Their protocol spreads repetitions over a month in rounds of
3, the same interleaving idea as our harness. Nothing changes T7.

## rebello-2020-fsync

```yaml
title: Can Applications Recover from fsync Failures?
authors: Anthony Rebello, Yuvraj Patel, Ramnatthan Alagappan, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau
year: 2020
venue: USENIX ATC 2020; extended in ACM TOS 17(2), 2021, doi 10.1145/3450338
doi: none for ATC (USENIX open access; https://www.usenix.org/conference/atc20/presentation/rebello)
record: s2:2423d3b6040c5425c19e92ee58ac1b676c0f6ba9
fulltext: USENIX open PDF (copy taken by the earlier review)
local: /home/tux/graphlab/papers/testing/2020-rebello-fsync-failures.pdf sha256:81793e13087ca8b5922baa9356cee7c43f51c0c690fe178dc9fedb6f6a1d9c7a
read: partial
read_parts: [abstract, §1–2, §3.3 file-system findings (Table 1), §4.3 application findings (Table 2; LMDB, LevelDB, PostgreSQL), §5 findings #1–#9]
retrieved: 2026-11-30
area: r7-trust
cites: [gunawi-2008-eio, ganesan-2017-cords]
cited_by: []
```

**Problem and contract.** What do ext4, XFS and btrfs do when `fsync` fails, and do five
applications (Redis, LMDB, LevelDB, SQLite, PostgreSQL) recover correctly?

**How it works.** dm-loki injects a write error on chosen blocks (by access pattern, not
time). File systems are studied with micro-workloads; applications with CuttleFS, a FUSE
file system that emulates each file system's post-failure behaviour (page content kept
or reverted, page clean or dirty, error immediate or delayed), with and without page
eviction and application restart.

**Results, with their conditions.** Abstract, §3.3: all three file systems **mark pages
clean after a failed fsync**, so a retry does not write them; ext4 and XFS keep the new
contents in the page cache, btrfs reverts to the previous state; ext4 data=journal may
report the failure late. §4.3, Table 2: Redis ignores fsync errors; LMDB shows
**FalseFailures** — the meta-page sector was persisted though fsync failed on another
sector of that page, the error is reported, and after restart readers see the "failed"
transaction; LevelDB, SQLite, PostgreSQL lose or corrupt data in some modes. §5: #1
behaviour is not uniform; #2 copy-on-write handles failures better; #4 file-system
fault tests do not continue running after the failure; #7 no application retries fsync;
#8 recovery that reads the page cache can use data that is not on disk; #9 application
tests mock return codes instead of injecting block faults.

**Limits.** Linux 5.x, three file systems; single injected fault types; CuttleFS
emulation, not real devices, for the application half.

**Takeaways for Everygraph.**
1. Spec § 8 states the rule (failed write or sync → writer poisoned, sync never retried,
   commit not acknowledged; the protocol relies only on bytes whose sync succeeded).
   `everygraph_io::faults` models both page-cache outcomes (`AfterFailedSync::KeepNew`,
   `Revert`) and `format/tests/faults.rs` l. 148–218 sweeps every operation. Challenge 1g
   is **done**.
2. FalseFailure is real for us too: if the step-4 sync fails, the header may be on disk.
   `a_failed_write_poisons_the_writer_and_the_file_reads_as_before` already expects
   generation 2 when the failure is at the header write or the last sync
   (`tests/container.rs` l. 1268–1276). So the CLI must say "outcome unknown", never
   "not written". Test: a CLI-level fault run that fails the last sync and checks the
   message.
3. Gap (#4, #8): `Faulty::sync` sets `durable = read_all(inner)` after a **successful**
   sync (`faults.rs` l. 200–205). After a KeepNew failure, a later successful sync would
   therefore count never-written pages as durable — the opposite of Linux, where those
   pages are clean and stay unwritten. Our tests stop at the failure (the writer is
   poisoned; the follow-up writer runs on a plain `MemorySource`), so this optimistic
   rule is never exercised. Fix: track "clean but not durable" ranges after a failed
   sync; a later sync makes them durable only if rewritten. Then test: fail sync k, open
   a new writer on the **same** Faulty sink, commit, crash; the crash image must read as
   the new commit or the last good one. The spec argues it holds (a commit rewrites every
   byte past the committed end); this makes it a test.

**Safe claims and do-not-claim.** Safe: "after a failed fsync Linux file systems mark the
pages clean; a retried fsync proves nothing (Rebello et al. 2020)". Do not claim we tested
on real failing devices.

**Citation leads.** PostgreSQL "fsyncgate" thread (2018); Jaffer et al. FAST 2019
(dm-inject); FreeBSD re-dirty behaviour; TOS 2021 extension.

**Decision proposed.** adopt the Faulty durability fix and the continuation test (small).

## rigger-2020-norec

```yaml
title: Detecting Optimization Bugs in Database Engines via Non-Optimizing Reference Engine Construction
authors: Manuel Rigger, Zhendong Su
year: 2020
venue: ESEC/FSE 2020
doi: 10.1145/3368089.3409710
arxiv: 2007.08292
record: arxiv:2007.08292
fulltext: https://arxiv.org/pdf/2007.08292
local: /home/tux/graphlab/papers/r7-trust/2020-rigger-norec.pdf sha256:d8ab4346ac1dad11371f98232ecf8d3639991e6d3a28d932043a1a7a345a4f2a
read: partial
read_parts: [abstract, §1, §3 (approach), §4.4 (comparison to PQS)]
retrieved: 2026-11-30
area: r7-trust
cites: [rigger-2020-pqs]
cited_by: [rigger-2020-tlp, ba-2024-cert]
```

**Problem and contract.** Optimization bugs: the optimizer changes a query's result. NoREC
rewrites an optimizable query (`SELECT … WHERE p`) into one the DBMS cannot optimize
(`SELECT p FROM …`, then count TRUE values), so the DBMS itself becomes the non-optimizing
reference. The two row counts must agree.

**How it works.** One rewrite rule; the oracle is under 200 lines (§ 4.4), against PQS's
"more than 200 LOC" for one comparison operator alone.

**Results, with their conditions.** 159 previously unknown bugs in PostgreSQL, MariaDB,
SQLite and CockroachDB, 141 fixed; 51 optimization bugs, the rest errors and crashes
(abstract). By manual comparison, NoREC could have found 52.7% of the bugs PQS found
(§ 4.4; reported as stated, not rechecked case by case).

**Limits.** Only predicates in WHERE; bugs that hit both forms pass.

**Takeaways for Everygraph.** The idea "the system against itself with the optimization
switched off" is what our determinism grid already does for physical choices: the
planner's regimes, the four edge-map sources, mask vs materialized views
(`crates/everygraph-determinism`, `views.rs`). Status: **level**. One gap: a forced
"naive" path for each kernel (no frontier switching, no direction optimization, no
pruning) compared against the optimized one; where a kernel has a work-avoidance path
(r1-ooc's pruning proposals), the forced naive path is the cheapest oracle for it.
Cost: a `Force` flag already exists in the planner (`planner/mod.rs` `Force`); test code
only.

**Safe claims and do-not-claim.** Safe: "rewriting a query so the optimizer cannot act
gives a cheap reference." Do not claim it finds logic bugs outside the optimizer.

**Citation leads.** TLP, PQS, CERT; "differential testing" (McKeeman 1998).

**Decision proposed.** adopt — require every work-avoidance or pruning path to have a
forced non-pruned twin in the determinism grid.

## rigger-2020-pqs

```yaml
title: Testing Database Engines via Pivoted Query Synthesis
authors: Manuel Rigger, Zhendong Su
year: 2020
venue: OSDI 2020
arxiv: 2001.04174
record: s2:26ca95a72994fdba1c1855eb6b699f98c992b5f4 (DBLP conf/osdi/RiggerS20; arXiv 2001.04174)
fulltext: https://www.usenix.org/system/files/osdi20-rigger.pdf
local: /home/tux/graphlab/papers/r7-trust/2020-rigger-pqs.pdf sha256:c9fb56b3d545c929c129802fd0e7e0070a31f7d908e0ba5371693d133601b8be
read: abstract
read_parts: [abstract, §1 first page]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [rigger-2020-norec, rigger-2020-tlp]
```

**Problem and contract.** Pick a random "pivot" row; synthesize a query whose predicate is
true for that row (by evaluating the expression in the tester); the DBMS must return the
row. 121 unique bugs in SQLite, MySQL and PostgreSQL, 96 fixed or verified (abstract).

**Takeaways for Everygraph.** The pivot idea maps to point queries and traversal (m7):
pick a node, build a query that must contain it (its neighbours within k hops, a path
known to exist), check membership. It needs a tester-side evaluator, which is the cost
NoREC and TLP avoid (NoREC § 4.4). Lower priority than graph cutting and TLP for views.

**Safe claims and do-not-claim.** Safe: "a containment oracle found many logic bugs."
Do not claim more than one-row containment is checked.

**Citation leads.** NoREC, TLP.

**Decision proposed.** defer — only for the query layer (m7), after TLP-style view tests.

## rigger-2020-tlp

```yaml
title: Finding Bugs in Database Systems via Query Partitioning
authors: Manuel Rigger, Zhendong Su
year: 2020
venue: OOPSLA 2020 (PACMPL 4, OOPSLA)
doi: 10.1145/3428279
record: crossref:10.1145/3428279
fulltext: https://www.manuelrigger.at/preprints/TLP.pdf (authors' preprint)
local: /home/tux/graphlab/papers/r7-trust/2020-rigger-tlp.pdf sha256:f2451448da602b43a06e9d14ba7be5e30c01710ddba592fcd6c4349e5f2987c3
read: partial
read_parts: [abstract, §1, §3 (Table 1, the oracles), §5 (Tables 2–4)]
retrieved: 2026-11-30
area: r7-trust
cites: [rigger-2020-pqs, rigger-2020-norec]
cited_by: [mang-2025-graph-cutting, ba-2024-cert]
```

**Problem and contract.** Logic bugs: a query returns a wrong result set without crashing.
No reference engine is needed. Query Partitioning derives n queries whose results,
composed by a fixed operator, must equal the original result. Ternary Logic Partitioning
(TLP) splits on a predicate p: rows where p, NOT p, and p IS NULL hold; their union (or the
aggregate of the parts) must equal the unfiltered query.

**How it works.** SQLancer generates a database and a random query Q; for a random p it
issues Q with `WHERE p`, `WHERE NOT p`, `WHERE p IS NULL` and composes with UNION ALL, or
recombines aggregates (SUM of SUMs, MIN of MINs; Table 1). Different oracles test WHERE,
GROUP BY, HAVING, DISTINCT and aggregates.

**Results, with their conditions.** 175 previously unknown bugs in six DBMSs (SQLite,
MySQL, CockroachDB, TiDB, DuckDB, H2), 125 fixed; 77 logic bugs, the rest errors and crashes
(abstract, Table 3). By oracle: 60 bugs with WHERE, 10 aggregate, 3 HAVING (Table 4, the
rest by others). Campaign by the authors over months; bugs counted by developer response.

**Limits.** Composition must be exact; floating aggregates (AVG, SUM of doubles) need
care, and the authors restrict them. Partitioning misses bugs common to all partitions.

**Takeaways for Everygraph.**
1. The view layer (`everygraph-query`, ADR 0010) has an exact TLP analogue: for a node or
   edge predicate p, view(p) and view(NOT p) partition the parent's edges; per-node
   degrees add, edge counts add, and for kernels that sum over edges (degree, weighted
   degree, triangle count of an edge partition is not additive — use only additive ones)
   results compose. It needs no reference. Where: `crates/everygraph-query/tests/`, beside
   the model tests. Cost: tens of lines with the existing view generators. Test: seed a bug
   in the predicate evaluator (off-by-one on a range bound) and see that the relation
   catches it.
2. For graph kernels the partition idea is graph cutting (mang-2025-graph-cutting), from the
   same group; prefer it there.

**Safe claims and do-not-claim.** Safe: "partitioning oracles found many logic bugs in
mature DBMSs without a reference implementation." Do not claim they find bugs present in
every partition, or that bug counts compare across tools.

**Citation leads.** NoREC, PQS, GSlicer (graph cutting), "Testing database engines via
query plan guidance" (Ba & Rigger ICSE 2023), DuckDB's own sqllogictest suite.

**Decision proposed.** adopt (for views) — exact, cheap, no reference needed.

## rigger-2022-intramorphic

```yaml
title: "Intramorphic Testing: A New Approach to the Test Oracle Problem"
authors: Manuel Rigger, Zhendong Su
year: 2022
venue: Onward! 2022, 128-136
doi: 10.1145/3563835.3567662
record: crossref:10.1145/3563835.3567662 (arxiv:2210.11228v1)
fulltext: https://arxiv.org/pdf/2210.11228
local: /home/tux/graphlab/papers/r7-trust/2022-rigger-intramorphic.pdf sha256:daf0dc52e38005f2c07b73d95f0fb7e732599aa94d1f77382484fde47a2a4e04
read: partial
read_parts: [abstract, §1-3 (methodology, comparison with regression/differential/metamorphic testing), §4 examples skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [mckeeman-1998-differential, rigger-2020-norec, rigger-2020-tlp, segura-2016-survey]
cited_by: []
```

**Why here.** Lead (b) from the area lead. A white-box cousin of metamorphic testing that fits
an engine with many interchangeable internal components.

**Problem and contract.** A test oracle that relates the output of the program P on input I
to the output of a *modified* program P' on the same input, for a known relation. Example:
replace `>=` with `<=` in a sort; the output must be the reverse (abstract, §2). A special
case P(I) = P'(I) covers interchangeable components (bubble sort vs quicksort) and builds with
different compilers or options, which is close to differential testing (§3).

**How it works.** The developer, who knows the internals, builds variants of a component with
a predictable effect on the output. Vision paper with three worked examples (AST printing,
etc.; §4). No evaluation.

**Results, with their conditions.** None quantitative; illustrations only.

**Limits.** Authors: variants must be maintained; principled ways to build them are future
work (§3). Mine: no evidence of effectiveness; a variant can share the bug it is meant to find
(the authors' own example notes the reverse sort may share the index bug).

**Takeaways for Everygraph.**
1. *Cheap relations the black-box list misses.* Inside our kernels: WCC with max-label instead
   of min-label propagation must give the same partition (labels mapped); BFS visiting
   neighbours in reverse order must give the same levels; a reducer with reversed block order
   must give the same integer results (and, with ExactSum, the same float bits); PageRank with
   the in-adjacency pull vs out-adjacency push must agree within the fixed-point bound (the
   oracle already uses push in `pagerank_fixed_point`). Where: test-only cfg switches in
   `everygraph-kernels`, run by the plug-in harness beside m3-16. Cost: a switch per kernel.
2. *Order.* After m3-16's black-box relations; intramorphic variants cost code in the product
   crates, so add one only where a seeded bug or mutant survives the black-box set.
3. It names what our cross-configuration identity already is (the P(I) = P'(I) case).

**Safe claims and do-not-claim.** Safe: "intramorphic testing relates outputs of a program and
a modified variant (Rigger & Su 2022)". Do not cite it for effectiveness; it reports none.

**Citation leads.** Zenodo notebook 10.5281/zenodo.7229326 (examples); later applications
of intramorphic testing to DBMSs or compilers (search 2023-2026).

**Decision proposed.** defer (use only to kill survivors of m3-16 and cargo-mutants).

## salmon-2011-philox

```yaml
title: Parallel random numbers: as easy as 1, 2, 3
authors: John K. Salmon, Mark A. Moraes, Ron O. Dror, David E. Shaw
year: 2011
venue: SC '11 (International Conference for High Performance Computing, Networking, Storage and Analysis), 1–12
doi: 10.1145/2063384.2063405
record: openalex:W2075075402
fulltext: local copy (earlier review; D. E. Shaw Research page)
local: /home/tux/graphlab/papers/numerics/2011-salmon-philox.pdf sha256:841f68114b052f436a818680c90d685ce796e492a448a1064e939adefbe596c6
read: full
read_parts: [§1–2 (definitions, period, Crush-resistance), §3 skimmed, §4 (Threefry, Philox, multiplier search), §5 Table 2, §6]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [steele-2014-splitmix, lecuyer-2017-parallelrng]
```

**Problem and contract.** Random numbers for massively parallel machines without per-
stream state or sequence: x_n = b_k(n), a keyed bijection of a counter. Any thread can
compute any draw; results are "machine-independent … even with different levels of
physical parallelism" (§1). Not cryptographic for Philox/Threefry (ARS and AES are
cipher-based).

**How it works.** Philox-N×W-R (§4): a Feistel-like S-P network whose S-box is
hi(a·M) ⊕ k ⊕ L and lo(a·M), with the key bumped by Weyl constants each round.
Multipliers found by searching for avalanche in few rounds (0xD2511F53, 0xCD9E8D57 for
4×32). Four rounds fail avalanche; full Crush-resistance (SmallCrush, Crush, BigCrush,
plus multistream and substream layouts of keys and counters, §2.2) was verified at 7
rounds for Philox4×32; 10 rounds is the recommended version with "safety margin".
Period of a 4×32 counter: 2^130 values per key; 2^64 keys.

**Results, with their conditions.** Table 2 (Xeon X5667 one core, gcc 4.5.3; GTX580;
HD6970; same portable source):
| generator | CPU cpB | NVIDIA GB/s |
|---|---|---|
| Philox4×32-7 | 2.4 | 201.6 |
| Philox4×32-10 | 3.6 | 145.3 |
| Philox4×64-10 | 3.2 | 61.5 |
| Threefry-4×64-20 | 1.9 | 52.8 |
| Mersenne Twister | 2.0 | 18.3 |
| MRG32k3a (MKL, 1000×4 output) | 3.8 | — |
Recommendation (§5): AES-NI if available; otherwise Threefry-4×64-20 on CPUs and
Philox-4×32-10 on GPUs. "No clear winner emerges".

**Limits.** Statistical evidence only (TestU01); no proof. 2011 hardware. cpB is bulk
throughput; one-draw latency is not reported.

**Takeaways for Everygraph.**
1. `everygraph_core::rng::draw` (crates/everygraph-core/src/rng.rs) is Philox4×32-10 with
   key = seed XOR (purpose tag × 0x9E3779B97F4A7C15) and a four-word counter [entity,
   level, round, draw]. This matches the paper's intended use: keys select streams,
   counters address draws; layouts of that kind are the ones tested in §2.2.
2. Speed: 3.6 cpB ≈ 58 cycles per 128-bit block on a 2010 core; our use is one block per
   node per round, so it is not a bottleneck unless a draw is made per edge. On a CPU,
   their own data say Threefry-4×64-20 or Philox4×64-7 would be about 2× faster
   (1.9–2.0 cpB). Philox4×32 was kept for 32-bit multiplies, which are the same on every
   target including wasm32 and i686 (rng.rs header). That reason still holds.
3. Rounds: 7 is the measured minimum; 10 is margin. Dropping to 7 would save ~1/3 of the
   cost but change every draw (a numerics-version bump). Not worth it.
4. A gap the paper does not address: draws of 64-bit entities (edge offsets) use counter
   words 0 and 1; keys of 64 bits leave no room for a level in the key. Our schema puts
   level in the counter or in the purpose: consistent with the paper.

**Safe claims and do-not-claim.** Safe: "Philox4×32-10 passes BigCrush with three rounds
of margin and is counter-based (Salmon et al. 2011)". Do not claim it is the fastest CPU
option (their Table 2 says otherwise) or cryptographically secure.

**Citation leads.** Random123 library; Widynski 2020 Squares (in numerics/); Manssen et
al. 2012 (GPU RNG tests); L'Ecuyer et al. 2017 (lecuyer-2017-parallelrng); Steele et al.
2014 (steele-2014-splitmix); PractRand results for Philox (not found in a paper).

**Decision proposed.** adopt (keep Philox4×32-10); no change.

## sassaman-2013-langsec

```yaml
title: Security Applications of Formal Language Theory
authors: Len Sassaman, Meredith L. Patterson, Sergey Bratus, Michael E. Locasto
year: 2013
venue: IEEE Systems Journal 7(3), 489–500
doi: 10.1109/JSYST.2012.2222000
record: crossref:10.1109/JSYST.2012.2222000
fulltext: journal version not open; read the Dartmouth technical report TR2011-709 (Nov 2011, same title, adds Anna Shubina) at https://www.cs.dartmouth.edu/~sergey/langsec/papers/langsec-tr.pdf
local: /home/tux/graphlab/papers/r7-trust/2011-sassaman-langsec-tr.pdf sha256:84a18480481e6e5219283f4677ecaeb01b75b94255ca54c4da3360aa2a78ac1c
read: partial
read_parts: [TR only: abstract, §1–2, §3.1 (Chomsky hierarchy, length fields), §6 (parse tree differential), §10 (principles 1–2, Postel)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [bratus-2017-parser]
```

**Problem and contract.** Treat valid inputs as a formal language and input handling as
its recognizer; exploits are unexpected computation by crafted input.

**How it works.** §3.1: a length field that says how long another part is makes the
language at least context-sensitive (HTTP Content-Length, IPv4 IHL). §5.2 proves PKCS#1
context-sensitive. §6: "parse tree differential" — two implementations parse one input
into different trees (X.509 CN with an embedded NUL). §10 Principle 1: grant the parser
minimal computational power; Principle 2: composition is secure only if the components'
parsers are equivalent; strict reading of Postel's law.

**Results, with their conditions.** Position paper; examples, one proof, no measurement.
The TR is the predecessor of the journal paper; I did not read the journal text
(IEEE, closed; tried langsec.org/papers/langsec-tr.pdf — no response).

**Limits.** Theory-heavy; equivalence of parsers is undecidable beyond simple classes,
so the advice is design restraint, not a check.

**Takeaways for Everygraph.** Principle 2 is a test: wherever two readers of one format
exist (`Container::open` vs `verify`; later a browser `.egmap` reader vs the Rust one;
our Parquet wrapper vs DuckDB/pyarrow), differential fuzz them and require the same
accept/reject and the same values. The container fuzz target already does the first
pair. Cost: one target per new reader. Our formats keep length fields (context-
sensitive by nature); the mitigation is R-lengths in bratus-2017-parser.

**Safe claims and do-not-claim.** Safe: "length fields make a format context-sensitive
(Sassaman et al.)". Do not cite the journal version as read.

**Citation leads.** Kaminsky, Patterson, Sassaman "PKI layer cake" (FC 2010);
Bratus et al. ;login: 2011 "Exploit programming"; Bangert & Zeldovich Nail (OSDI 2014).

**Decision proposed.** adopt (differential rule for any second reader); otherwise monitor.

## schloegel-2024-sok-fuzzing

```yaml
title: "SoK: Prudent Evaluation Practices for Fuzzing"
authors: Moritz Schloegel, Nils Bars, Nico Schiller, Lukas Bernhard, Tobias Scharnowski, Addison Crump, Arash Ale-Ebrahim, Nicolai Bissantz, Marius Muench, Thorsten Holz
year: 2024
venue: 2024 IEEE Symposium on Security and Privacy (SP), 1974–1993
doi: 10.1109/sp54263.2024.00137
record: crossref:10.1109/sp54263.2024.00137 ; arxiv:2405.10220
fulltext: https://arxiv.org/pdf/2405.10220 (author version)
local: /home/tux/graphlab/papers/r7-trust/2024-schloegel-sok-fuzzing.pdf sha256:9d51d87a7c85b626d5bb020461bc344ae33c9f4d1cc55d3807c1b3582d3da020
read: partial
read_parts: [abstract, §1, §2 (Klees et al., FuzzBench and Böhme et al. guidelines), §3.1–3.2.6 (literature analysis: reproducibility, targets, baselines, setup, metrics, statistical evaluation, Fig. 4); not read: §3.2.7 onward, §4 case studies, §5–6 revised guidelines]
retrieved: 2026-11-30
area: r7-trust
cites: [klees-2018-fuzzing]
cited_by: []
```

**Why this work.** Found by the citation graph (r7-trust-seeds-testing, a citer of
klees-2018-fuzzing). A 2024 check of whether Klees et al.'s rules hold in practice; it bears
on what our fuzz campaigns and E7 can claim.

**Problem and contract.** How 150 fuzzing papers (2018–2023, top security and SE venues)
evaluate their claims, and whether eight of them reproduce.

**Results, with their conditions.** (§3.2)
- 63% of papers run no statistical test; 55% use fewer than 10 trials in at least one
  experiment; 73% give no measure of uncertainty; 88% give no effect size.
- With three trials per arm, the Mann–Whitney U test can never reject at α = 5% even for
  fully separated samples (worked example, §3.2.6). "A statistical evaluation should use a
  sufficient number of trials, ideally 10 or more, and use a robust test."
- 56% run at least one 24-hour experiment; 25% do not state the cores; 5% allocate
  resources unfairly, including preprocessing time not charged to the new tool.
- Benchmarks with injected bugs (LAVA-M, CGC) are still used though considered flawed.

**Limits.** Fuzzing research, not fuzzing in CI; we did not read the case studies or the
revised guidelines (§4–6).

**Takeaways for Everygraph.**
1. E7 (output-signature corpus against the fixed corpus) needs at least 10 trials per arm,
   a rank test with an effect size (Vargha–Delaney Â12) and seeded bugs from our own
   history, not injected ones; three trials cannot show a difference.
2. Our nightly 1-hour and PR 5-minute campaigns are regression checks, not evaluations;
   report them as "no crash in this time on this corpus" only (confirms § 4.3).
3. Charge any preprocessing (corpus distillation, dictionary build) to the arm that uses it.

**Safe claims and do-not-claim.** Safe: "in 150 recent fuzzing papers, 63% ran no
statistical test and 55% used fewer than 10 trials somewhere (Schloegel et al. 2024)". Do
not cite it for the reproduction outcomes (not read).

**Citation leads.** Böhme et al. "On the reliability of coverage-based fuzzer
benchmarking" (ICSE 2022); FuzzBench; Magma; the guidelines repository
github.com/fuzz-evaluator/guidelines.

**Decision proposed.** adopt: E7's design (≥ 10 trials, rank test plus effect size).

## schone-2021-zen2

```yaml
title: Energy Efficiency Aspects of the AMD Zen 2 Architecture
authors: Robert Schöne, Thomas Ilsche, Mario Bielert, Markus Velten, Markus Schmidl, Daniel Hackenberg
year: 2021
venue: IEEE Cluster 2021
doi: 10.1109/Cluster48925.2021.00087
arxiv: 2108.00808
record: arxiv:2108.00808
fulltext: https://arxiv.org/pdf/2108.00808
local: /home/tux/graphlab/papers/measurement/2021-schone-zen2-energy.pdf sha256:84beaf434a131b95f3e55d2317eeb5f4bb3029f7442a1e2e600a44d6aee8261b
read: partial
read_parts: [abstract, §I–II, §VII RAPL (re-read for this card, incl. Fig. 9); the rest was read in full by the 2026-11 review (sota-measurement.md row 16)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [raffin-2024-rapl-software]
```

**Problem and contract.** How AMD Zen 2 (EPYC 7502) manages frequency, idle states and
power, and how good its RAPL energy counters are, against external AC measurement.

**Results, with their conditions.** RAPL on Zen 2 is **modelled, not measured**: compute-
only workloads show inconsistent power, memory-access energy is not fully captured, there
is **no DRAM domain**, and the package domain reports much lower power than the external
meter; RAPL "cannot be used to accurately estimate and therefore optimize for total system
power", unlike Intel since Haswell (§ VII, Fig. 9). Frequency changes wait for a 1 ms
window; an idle sibling thread at a higher P-state lifts the active core's frequency.

**Limits.** One server CPU generation (Zen 2); our host is Zen 4 desktop (Ryzen 9 7950X).
That Zen 4 behaves the same is an inference; Raffin & Trystram confirm only that Zen 1–4
expose package and core domains, not their accuracy.

**Takeaways for Everygraph.** For m9-17: energy from RAPL on this host may compare two
runs of ours on the same machine (same model, same bias) as an exploratory ratio, but it
is not machine energy and not comparable across vendors; it needs root access
(lipp-2021-platypus). An external meter (a smart plug with logging) is the honest
alternative; it needs hardware the host does not have (the owner's hands).

**Safe claims and do-not-claim.** Safe: "on Zen 2, RAPL energy is modelled and misses
memory energy." Do not write energy numbers from RAPL on AMD as measured joules.

**Citation leads.** Hackenberg et al. 2013/2015 (Intel RAPL validation); Raffin & Trystram
2024; Zen 3/Zen 4 RAPL validation (not found yet).

**Decision proposed.** adopt as the rule for m9-17's energy column; defer energy itself.

## segura-2016-survey

```yaml
title: A Survey on Metamorphic Testing
authors: Sergio Segura, Gordon Fraser, Ana B. Sánchez, Antonio Ruiz-Cortés
year: 2016
venue: IEEE TSE 42(9), 805-824
doi: 10.1109/TSE.2016.2532875
record: crossref:10.1109/TSE.2016.2532875 (s2:59aae60c09f779c8581a5f23711e6b0310198424, openAccess GREEN, CC BY-NC-ND)
fulltext: https://idus.us.es/bitstreams/d8fffc33-4eb5-4bb4-a3d6-c4ddab3f7cb6/download (authors' version, idUS, Univ. Sevilla handle 11441/38271)
local: /home/tux/graphlab/papers/r7-trust/2016-segura-metamorphic-survey.pdf sha256:2e7996d42db8bf5bfc163ab6ad36cc897bf3fe0376d486aadcb10e47f88b1a0b
read: partial
read_parts: [abstract, §1-2, §4.1-4.3, §6.1-6.6, §7 (Challenges 1-6); §5 application domains skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [chen-2018-metamorphic, ba-2026-coverage, rigger-2022-intramorphic]
```

**Problem and contract.** A systematic survey of 119 papers on metamorphic testing (MT),
1998-2015: how relations (MRs) are built and chosen, how source inputs are generated, where
MT was applied, and how papers evaluate it. No new experiment.

**How it works.** Literature review with stated search and selection (§3). The relevant parts
are §4.1 (properties of good MRs), §4.3 (source test cases), §6 (evaluation practice) and §7
(open challenges). The idUS deposit also holds a 159-page technical report (v1.3) with the
per-paper tables; I stored it but did not read it
(`/home/tux/graphlab/papers/r7-trust/2016-segura-metamorphic-report-v1.3.pdf`).

**Results, with their conditions.** All are secondary evidence, summarised from cited studies:
- Good MRs make the follow-up execution *differ* from the source one (Chen et al. [27];
  confirmed by several studies; Cao et al. [47]: 83 faulty programs, fault detection correlates
  with distance between execution profiles, branch-coverage Manhattan distance) (§4.1).
- MRs "in the form of equalities or linear equations" and MRs close to the implementation
  were less effective; good MRs come from the *semantics* of the problem (Mayer & Guderlei
  [38], determinant programs with seeded faults) (§4.1). Contradicted by [27]: no settled
  guideline (Challenge 1).
- MRs targeting *components* beat MRs on the whole system (Just & Schweiggert [49,50];
  Xie et al. [51]) (§4.1).
- Composing MRs works when the parts have similar "tightness" (Liu et al. [54]) (§4.2).
- Random source inputs beat hand-written ones as seeds for MRs in [68], [69] (§4.3).
- Papers use mostly 5-9 MRs (39%); "fewer than 10 is usually sufficient" (Fig. 9, §6.4).
- Liu et al. [4] (TSE 2014): 3-6 diverse MRs, even ad hoc, had fault detection similar to a
  full oracle on five algorithmic programs (§6.6).
- About 295 real faults found by MT in 36 tools by 2015 (§6.3); most evaluations use mutants.

**Limits.** Survey-level claims; the strength of each depends on small studies with seeded
faults in small programs (§6.1: sizes 12-12,795 LOC). "Fewer than 10 MRs suffice" is a count
of what papers did, not a measured saturation. Effectiveness metrics are mutation score and
fault-detection ratio (§6.5), which inherit the limits in just-2014-mutants.

**Takeaways for Everygraph.**
1. *Order of m3-16's relations.* The surveyed evidence ranks relations by how different the
   follow-up run is and by tightness. For graph kernels this favours R2 disjoint union and
   R3 induced subgraph (different sizes, different chunk boundaries, exact composition), R5
   reverse (different adjacency source), R7 scaling by 2^k (bit-exact, very tight) over R1
   relabel (same structure, mostly same paths) and R12 isolated nodes (loose: few paths
   change). Cheapest test: measure each relation's kill count on the seeded bugs and on
   cargo-mutants mutants of one kernel (see ba-2026-coverage for a cheaper proxy).
2. *Component-level relations.* Put relations on the edge-map framework and the reducers
   (m3-01) as well as on whole kernels; the survey's evidence favours component MRs.
3. *Stop at about 10.* The plan's R1-R13 is at the high end; build 5-6 diverse ones first,
   measure, then decide whether R8-R10, R12 earn their CI time.
4. Seeds for MRs should be random generated graphs plus the hand corpus, not the corpus alone.

**Safe claims and do-not-claim.** Safe: "a survey of 119 papers found MT applied widely and
mostly evaluated with mutants; good relations change the execution and are derived from the
semantics". Do not claim "3-6 relations equal an oracle" as a general law: it is one study of
five small programs (Liu et al. 2014), cited here second-hand.

**Citation leads.** Liu, Kuo, Towey, Chen, "How effectively does metamorphic testing
alleviate the oracle problem?", TSE 40(1) 2014; Mayer & Guderlei, COMPSAC 2006 [38]; Cao et al.
[47] (MR effectiveness vs test-case dissimilarity); (from memory, verify) Segura et al. 2018,
"Metamorphic relation patterns for query-based systems" (MET workshop) - directly relevant to
m7 views; Chen et al. 2016 METRIC (category-choice MR identification).

**Decision proposed.** adopt as the guideline source for m3-16's ordering and size (with the
caveats above); chase Liu 2014 and Segura 2018 patterns.

## shanmugavelu-2024-nonassociativity

```yaml
title: Impacts of floating-point non-associativity on reproducibility for HPC and deep learning applications
authors: Sanjif Shanmugavelu, Mathieu Taillefumier, Christopher Culver, Oscar Hernandez, Mark Coletti, Ada Sedova
year: 2024
venue: SC24-W: Workshops of the International Conference for High Performance Computing, Networking, Storage and Analysis, 170–179
doi: 10.1109/SCW63240.2024.00028
record: crossref:10.1109/scw63240.2024.00028 ; arxiv:2408.05148
fulltext: https://arxiv.org/abs/2408.05148 (v3, 30 Oct 2024)
local: /home/tux/graphlab/papers/r7-trust/2024-shanmugavelu-fp-nonassociativity.pdf sha256:9b2e598ad2ccf3545fa2705b8e54d01db323c8f1fd278bcde38c030040dc11b9
code: GitHub repository cited as [24] in the paper (not read)
read: full
read_parts: [§I–IV, Tables 1–4, Fig. 1–5, GNN case; §V LPU part skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Problem and contract.** Measure run-to-run variability from float non-associativity
in GPU parallel sums and PyTorch kernels, and the cost of deterministic alternatives.
Metrics: scalar V_s = 1 − |f_ND/f_D|; arrays: relative mean variation and the share of
differing elements V_c (§II).

**How it works.** Six CUDA/HIP sum variants (§III-A, Table 2): atomicAdd only (AO,
non-det), block tree + atomicAdd of partials (SPA, non-det), two kernels with the final
sum on CPU (TPRC, det), single pass with a retirement counter and a last-block tree
(SPTR, det) or sequential finish (SPRG, det), CUB (CU, det). OpenMP: `ordered` gives a
deterministic reduction on CPU (Table 3), but not across teams on devices.

**Results, with their conditions.**
- Table 4, 100 sums of 4,194,304 FP64 values, 10 runs: V100: SPA 6.456 ms, SPTR 6.469
  (−0.2%), TPRC 6.491 (−0.5%), CU 6.877 (−6.5%), AO 872 ms. GH200: SPA 3.019, CU 3.155
  (−4.5%), TPRC 3.226 (−6.9%), SPTR 3.254 (−7.8%). MI250X: TPRC fastest (6.275), SPA
  −1.9%. Conclusion: "no reason to calculate a parallel sum using nondeterministic
  atomicAdd operations, as the performance benefit is marginal at best".
- Variability of SPA tends to a normal distribution; AO does not (Fig. 1–2); max |V_s|
  grows like √n for U(0,10) inputs.
- PyTorch on H100: scatter_reduce and index_add (the GNN message-passing primitives) give
  V_c near 1 for many shapes (most runs differ); a GraphSAGE model on Cora trained 1,000
  times ends with 1,000 different weight sets (§IV). A deterministic scatter_reduce was
  unavailable (runtime error) despite the documentation.

**Limits.** GPU only; one-dimensional sums; timing excludes transfers; the LPU part is
vendor work (authors from Groq). The deterministic sums fix the tree; they are not
order-free accumulators (no exact or binned variant tested).

**Takeaways for Everygraph.**
1. For plain reductions, a fixed tree costs 0–8% against atomics on modern GPUs. That
   matches our CPU stance: fixed reduction blocks for per-node work, exact accumulators
   for globals. If GPU kernels come (m9-05), use a fixed tree or integer atomics, never
   float atomics.
2. GNN aggregation = our pull/push sums: scatter-add with float atomics is the failure
   mode R5 forbids. A citable, recent measurement that it changes results in practice
   (1,000 of 1,000 training runs differ).
3. Their V_c and relative-variation metrics are a cheap way to report the size of
   differences in `fast` mode (ADR 0014 "not promised") instead of only "hash differs".

**Safe claims and do-not-claim.** Safe: "deterministic GPU sums were within 0.2–7.8% of
atomic-based ones (Shanmugavelu et al. 2024, V100/GH200/MI250X)". Do not claim this for
scatter/segmented sums: they did not time deterministic scatter_reduce.

**Citation leads.** Villa et al. 2009 (Cray XMT CG drift); PyTorch reproducibility notes;
Coll et al. on deep-learning nondeterminism (their [8–10], titles not verified).

**Decision proposed.** monitor; cite in docs for the GPU and GNN cases.

## shun-2014-phaseconcurrent

```yaml
title: Phase-concurrent hash tables for determinism
authors: Julian Shun, Guy E. Blelloch
year: 2014
venue: SPAA '14, 96–107
doi: 10.1145/2612669.2612687
record: openalex:W2047662881
fulltext: local copy (kernels review)
local: /home/tux/graphlab/papers/kernels/2014-shun-phase-concurrent-hash.pdf sha256:0465bcb58dd4ea6a23f0356c628ff58de849b545905e990077e53f3eca0a2b6c
read: full
read_parts: [§1–7, Fig. 1–5, Tables 1–8; correctness proofs of §4 skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [blelloch-2012-internal]
cited_by: []
```

**Problem and contract.** A concurrent hash table whose state at any quiescent point
depends only on the set of operations applied, not their order (internal determinism of
the structure). Phase-concurrent: inserts with inserts, deletes with deletes, finds and
elements() together; types never mixed in time. Definitions (§1): external determinism
= same output for the same input; internal = some intermediate steps deterministic too.

**How it works.** Open addressing with prioritized linear probing, extending the
sequential history-independent table of Blelloch and Golovin: a higher-priority key
displaces a lower one (CAS), so the layout equals the one built by inserting in priority
order (§3–4). Deletes shift a replacement back, no tombstones. Duplicate keys combine
values with a commutative function (min or +) via double-word CAS (§4, "Combining").
elements() packs the table, so its output order is deterministic.

**Results, with their conditions.** 40-core 4× Xeon E7-8870, 80 hyperthreads, n = 10^8.
- Table ops: deterministic linearHash-D is 1.3–4.1× faster than hopscotch and chained
  hashing (phase-concurrent use), "only slightly" slower than its non-deterministic twin
  linearHash-ND; up to 52× over sequential linear probing; inserts 1.3× slower than
  random writes at load 1/3 (abstract, Tables 1–2).
- Applications, det ÷ non-det at 40h: remove duplicates 7–23% slower (Table 3); Delaunay
  refinement 0.033 vs 0.031 s (Table 4); suffix tree about equal (Table 5); edge
  contraction about 15% slower (Table 6: 0.154/0.136, 0.265/0.229, 0.272/0.235 s on
  3D-grid, random, rMat); BFS with a hash frontier vs non-det table about equal, but
  16–35% slower than array-based BFS (Table 7); spanning forest via hash reservations
  14–26% slower than array reservations (Table 8).

**Limits.** No resizing implemented (outlined only); phases must be separated by the
programmer; the "+" combine is deterministic only for an associative, commutative
operation in the machine type: for floats, CAS-accumulated + depends on arrival order
(not discussed). Integer keys and values only in the experiments.

**Takeaways for Everygraph.**
1. Edge contraction with a combining function is Leiden's aggregation step (community
   pairs → summed weights). Their 15% deterministic overhead is the cost of priority
   placement, with integer values. Our aggregation sums fixed-point i64 weights, so a
   "+" combine is order-free; any hash-based aggregation we add (m4-03, out-of-core
   buckets) can use a phase-concurrent, history-independent table and stay deterministic
   at ~1.15×, provided weights stay integer (R5). Note for the spec: never combine f64
   weights in a concurrent table.
2. The output order of a hash-based step must be a function of the key set: either a
   history-independent layout or a sort. Applies to any frontier or candidate list we
   build with a hash set (R8 covers std hash maps; this extends it to concurrent tables).
3. For question (2) the lesson is narrow: deterministic data structures cost 7–26% over
   non-deterministic twins on 40 cores, far below our 2.4–3.0×. So our gap is not
   explained by data-structure determinism; look at rounds and locality
   (nguyen-2014-dig, gottesburen-2022-deterministic).

**Safe claims and do-not-claim.** Safe: "a deterministic phase-concurrent hash table
costs about 15% over a non-deterministic one in edge contraction on 40 cores (Shun and
Blelloch 2014)". Do not claim it covers float combining.

**Citation leads.** Blelloch and Golovin 2007 (strongly history-independent hashing);
Shun et al. 2014 connected components ("simple parallel and deterministic" CC, their
[31]); Gao et al. lock-free linear probing; Herlihy et al. hopscotch hashing.

**Decision proposed.** monitor; adopt the two rules (integer combine only; key-set-
determined output order) into the spec of any future concurrent aggregation.

## sqlancer-2026

```yaml
title: SQLancer (automated testing of database systems), source tree
authors: SQLancer contributors (Rigger et al.)
year: 2026
venue: software
record: github:sqlancer/sqlancer
code: https://github.com/sqlancer/sqlancer @ a513c87781ed879e5aae6bc78f8b6c6056bd7a99 (MIT)
read: code
read_parts: [src/sqlancer/common/oracle/ (TestOracle.java, NoRECOracle.java, TLPWhereOracle.java, CERTOracle.java), src/sqlancer/ top-level (providers, reducers, OracleFactory)]
retrieved: 2026-11-30
area: r7-trust
cites: [rigger-2020-tlp, rigger-2020-norec, rigger-2020-pqs, ba-2024-cert]
cited_by: []
```

**Problem and contract.** The tool behind PQS, TLP, NoREC, CERT and later oracles, tested
on 20+ database systems. Read for its architecture: how a test-oracle collection stays
cheap to extend.

**How it is structured.** One interface, `TestOracle` (`check()`, plus an optional
reproducer for reduction). Generic oracles live once in `common/oracle/`: `NoRECOracle`
227 lines, `TLPWhereOracle` 206, `CERTOracle` 133 (wc, this commit). Each database is a
provider directory (`duckdb/`, `cockroachdb/`, …) that supplies generators and the few
system-specific hooks; `OracleFactory` per provider lists which oracles apply. Reducers are
shared (`StatementReducer`, `ASTBasedReducer`, `TransformationReducer`).

**Takeaways for Everygraph (architecture quality).** The shape fits m3-16: one relation
interface generic over the oracle's existing kernel plug-in (`crates/everygraph-oracle/
src/plugin.rs`), relations written once (≈ 100–250 lines each, as here), kernels opting in
per relation, and one shared reducer (a byte-driven generator gives it for free,
maciver-2020-hypothesis). Adding a kernel then costs a plug-in entry, not new oracle code;
adding a relation tests every kernel that opts in. Licence: MIT; ideas only, no code copied.

**Safe claims and do-not-claim.** Safe: "SQLancer keeps each oracle generic over a small
per-system interface." Do not quote line counts as effort estimates for Rust.

**Citation leads.** SQLancer's oracle list (EET, DQE, CODDTest) — later oracles, not read.

**Decision proposed.** adopt the structure for m3-16.

## steele-2014-splitmix

```yaml
title: Fast splittable pseudorandom number generators
authors: Guy L. Steele Jr., Doug Lea, Christine H. Flood
year: 2014
venue: OOPSLA 2014 (SPLASH '14), Proceedings, 453–472
doi: 10.1145/2660193.2660195
record: openalex:W2011998344
fulltext: https://gee.cs.oswego.edu/dl/papers/oopsla14.pdf (Doug Lea's page)
local: /home/tux/graphlab/papers/r7-trust/2014-steele-splitmix.pdf sha256:b649fa7c2462ef14ac4647d1b50481400ea622fe58e23fae7a0651d36338bdc1
read: full
read_parts: [§1–8, Fig. 11–18 (code), Tables 1–3, Fig. 19–20]
retrieved: 2026-11-30
area: r7-trust
cites: [salmon-2011-philox]
cited_by: []
```

**Problem and contract.** A fast PRNG object with a split() that returns a second,
"seemingly independent" generator without locks, for fork-join programs; reproducible
from a seed even in parallel (§1). Not for security: two outputs reveal the state (§8).
Became java.util.SplittableRandom in JDK 8.

**How it works.** State = (seed, γ), γ odd. next: seed += γ; output mix64(seed), where
mix64 is the MurmurHash3 finalizer (shifts 33, multipliers 0xff51afd7ed558ccd,
0xc4ceb9fe1a85ec53; Fig. 16). split: the new object gets seed' = mix64(next seed) and
γ' = mixGamma(next seed); mixGamma uses Stafford's "variant 13" mixer (0xbf58476d1ce4e5b9,
0x94d049bb133111eb), forces γ odd, and flips γ values with too few 01/10 bit pairs (§3).
Derivation from Leiserson–Schardl–Sukha DotMix by program transformation (§2). Each
γ gives a Weyl sequence of period 2^64; "almost 2^63" γ values (§8). jump(n) is seed +=
γ·n, so the generator is counter-based in form: output n = mix64(seed0 + n·γ).
About 9 64-bit ops per 64-bit output (abstract).

**Results, with their conditions.**
- Quality (Table 1): 16 γ values, sequential use: DieHarder 3.31.1, 7 runs × 110 tests
  (770): 11–19 "weak", 0–1 "failed"; TestU01 BigCrush, 3 runs × 160 (480): 0–3 suspect,
  0 clear failures. Mersenne Twister: 15 weak, 0 failed. Split patterns (Table 2,
  balanced trees of 2–256 generators, chained splits): BigCrush 0 failures.
  java.util.Random: 19 BigCrush failures on all three runs.
- Speed (Table 3, AMD 6278 and Intel X7560, JDK 8, median of 5): SR8 nextLong 247–274 M/s,
  1.55–8.29× java.util.Random and ThreadLocalRandom except nextInt (0.82–0.86×).
  Parallel streams scale about linearly: ~17× (AMD) and ~22× (Intel) at 32 threads.
Not tested: keyed or multi-dimensional counters; PractRand; correlations between
streams with nearby seeds and equal γ.

**Limits.** Authors' own (§8): γ choices and the suppression of "bad" γ rest on intuition
("engineering superstition"); more testing is needed. Seen here: two generators with the
same γ and seeds that differ by a multiple of γ produce the same sequence shifted (the
paper notes duplicate streams when seed and γ collide, §3); the quality evidence is for
sequences and split trees, not for a hash of structured counters.

**Takeaways for Everygraph.**
1. Question (4): SplitMix would be 4–6× cheaper per bit than Philox4×32-10 (9 ops per
   64 bits vs 10 rounds of 2 multiplies plus xors per 128 bits; inference from op
   counts, not measured). But our draws are keyed by (seed, purpose) and addressed by a
   four-word counter. Mapping that onto seed + n·γ needs a packing of entity, level,
   round and draw into one 64-bit n, and different keys would be offsets of one Weyl
   sequence: overlap is possible by construction. Philox mixes the key into every round
   and was tested for key/counter layouts (salmon-2011-philox §2.2). Keep Philox for
   results (rng.rs, R9).
2. SplitMix-style mixers are fine where no promise rests on independence: the code uses
   the variant-13 finalizer as a keyed hash in egmap/verify.rs l. 375–381 and as a test
   stream in everygraph-memtest and pq_bench. Leave them; do not let them reach results.
3. If a per-edge draw ever becomes hot (sampling), measure Philox4×32-7 or Philox4×64
   before any non-counter design; changing generator changes every result (provenance
   `numerics` bump).

**Safe claims and do-not-claim.** Safe: "SplitMix passes BigCrush in sequential and
split use and costs about 9 ops per 64 bits (Steele et al. 2014)". Do not claim
SplitMix streams are independent for arbitrary seeds, or that it is a counter-based
generator in the sense of Salmon et al.

**Citation leads.** Claessen and Pałka 2013 (splittable PRNG via crypto hash); Leiserson,
Schardl, Sukha 2012 (DotMix, pedigrees); Schaathun 2015 on splittable PRNG quality
(title and venue not verified); O'Neill PCG report; Vigna on SplitMix64/xoshiro.

**Decision proposed.** reject for result-bearing draws; monitor (no change to the
existing non-result uses).

## stelz-2025-bitrepro

```yaml
title: Bit-Reproducible Phylogenetic Tree Inference under Varying Core-Counts via Reproducible Parallel Reduction Operators
authors: Christoph Stelz, Lukas Hübner, Alexandros Stamatakis
year: 2025
venue: bioRxiv preprint 2025 (published as "Bit-reproducible parallel phylogenetic tree inference", Bioinformatics 2026, DOI 10.1093/bioinformatics/btag044)
doi: 10.1101/2025.06.02.656320
record: crossref:10.1093/bioinformatics/btag044; biorxiv api 10.1101/2025.06.02.656320 v1
fulltext: https://www.biorxiv.org/content/10.1101/2025.06.02.656320v1.full.pdf (preprint; the journal PDF answered with an HTML page)
local: /home/tux/graphlab/papers/r7-trust/2025-stelz-bitrepro-phylo.pdf sha256:ab497757ce23212e25386ac49842bd5d945129b47cb5cddd1bb569d8ad74b1f7
code: https://doi.org/10.5281/zenodo.15004918 (ReproRed, LGPL); https://doi.org/10.5281/zenodo.15017407 (RAxML-NG variant, GPL) — not read
read: partial
read_parts: [abstract, §1, §2 (ReproRed: fixed reduction tree decoupled from communication, Fig. 2–3), §4 results summary (divergence study, Fig. 4–5; slowdown)]
retrieved: 2026-11-30
area: r7-trust
cites: [ahrens-2020-binned, demmel-2015-reproducible]
cited_by: []
```

**Problem and contract.** Does the core count change the *high-level* result of a
heuristic search whose objective is a parallel float sum? And what does it cost to make
the result bit-identical for any core count?

**How it works.** ReproRed: the reduction follows a fixed binary tree over the ordered
elements, independent of which process holds which elements; each process reduces its
local subtrees and sends partial results along the fixed tree (Fig. 2–3). Applies to any
associative operation, not only sums.

**Results, with their conditions.** RAxML-NG on 10,130 empirical datasets, run at
different core counts: tree searches diverged on over 31% of datasets; 8% of the diverging
ones gave trees significantly worse than the best known (AU test, p < 0.05) (abstract,
Fig. 4–5). Bit-reproducible RAxML-NG: slowdown 0–12.7%, median 0.8%, up to 768 cores
(SuperMUC-NG). ReproRed all-reduce of 4.1×10^6 operands on 48–768 cores: 19.7–48.6 µs,
13–93% slower than a non-reproducible all-reduce; faster than ReproBLAS beyond 10,000
elements per core.

**Limits.** Distributed memory (MPI), one application; the divergence numbers are for
phylogenetics, whose searches are long and greedy.

**Takeaways for Everygraph.**
1. **Independent evidence that determinism changes answers, not only bits**: in a greedy
   heuristic search driven by float sums, the core count alone changed the final answer on
   31% of datasets, sometimes for the worse. Leiden and LPA are greedy searches of the same
   kind; this supports ADR 0014's default for community detection with evidence from
   outside graph work.
2. **The cheap mechanism is a fixed tree decoupled from the schedule** — what our reduction
   blocks of node ranges already do (ADR 0014 Consequences). The 0.8% median slowdown is
   the price there; our expensive part is Leiden's synchronous sub-rounds, not sums.
Licence: code is LGPL/GPL — read only, never copy.

**Safe claims and do-not-claim.** Safe: "in maximum-likelihood phylogenetics, varying the
core count made 31% of tree searches diverge; making the sums bit-reproducible cost a
median 0.8%." Do not transfer the 31% to Leiden; it is a different search.

**Citation leads.** Hübner & Stamatakis on reproducibility of RAxML; ReproBLAS; Villa et al.
2009 (non-associativity on multithreaded systems); Shanmugavelu et al. 2024.

**Decision proposed.** adopt as evidence for D14 (cite in ADR 0014's context); no code change.

## tan-2019-clouddbms

```yaml
title: "Choosing A Cloud DBMS: Architectures and Tradeoffs"
authors: Junjay Tan, Thanaa Ghanem, Matthew Perron, Xiangyao Yu, Michael Stonebraker, David DeWitt, Marco Serafini, Ashraf Aboulnaga, Tim Kraska
year: 2019
venue: PVLDB 12(12), pp. 2170–2182
doi: 10.14778/3352063.3352133
record: crossref:10.14778/3352063.3352133 (doi.org content negotiation)
fulltext: https://www.vldb.org/pvldb/vol12/p2170-tan.pdf
local: /home/tux/graphlab/papers/r7-trust/2019-tan-clouddbms.pdf sha256:428ea4202c6ce6a71575985f6a997267b2c1e309e7fcd2d13576ff5c812f9c4a
read: partial
read_parts: [abstract, §1 findings, §3.5–3.6 instances and cost calculation, §4.2 initialization, §4.4 cost (Figs. 4–5)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [leis-2021-costoptimal]
```

**Problem and contract.** TPC-H SF 1000 on AWS across Redshift, Redshift Spectrum, Athena,
Presto, Hive and Vertica, with S3, EBS or instance storage. Compares run time and dollars;
the authors say the comparison is not apples-to-apples (abstract, §3).

**How it works.** Cost = compute (runtime × on-demand node price, us-east-1, January 2019) +
storage ($/GB/month for S3 and EBS) + scan fees (Athena/Spectrum $5 per TB; S3 GETs) +
licence (Vertica, two extremes) (§3.6). Each query is run three times (§4). Query cost is
reported per query-suite run, cold start (including node initialization, which is billed)
and subsequent runs (§4.4, Fig. 4). Storage is reported per day (Fig. 5).

**Results, with their conditions.**
- Query cost tracks query time, except where pricing adds scan fees: Spectrum costs about 3×
  the others at similar speed (§4.4.1).
- Cost is the only way to compare Athena, whose resources are hidden (§4.4.1).
- EBS storage is an order of magnitude dearer than S3 (5× price, plus over-provisioning for
  IOPS) (§4.4.2).
- Initialization time differs widely and is paid for (§4.2).

**Limits.** Three runs, no variation reported in what I read. 2019 prices and versions.
Systems differ in hardware, so cost absorbs both engine and configuration.

**Takeaways for Everygraph.**
1. m9-17: charge the one-time work (map build, first load) to cost, and report "cold" and
   "warm" cost separately, as Tan's cold-start cost includes initialization. Cost: a second
   column. Test: for one kernel, is cold cost / warm cost > 2 at the m8-03 sizes?
2. When a competitor hides its resources (a service), only cost or wall time compares; when
   both are visible, report resources first.

**Safe claims and do-not-claim.** Safe: "cloud OLAP studies report dollars per query suite
from runtime × list price, cold and warm (Tan et al. 2019)". Do not use their dollar
numbers today.

**Citation leads.** Perron et al. SIGMOD 2020 (perron-2020-starling); Floratu et al. 2011.

**Decision proposed.** adopt (cold vs warm cost split).

## traini-2023-steadystate

```yaml
title: "Towards effective assessment of steady state performance in Java software: are we there yet?"
authors: Luca Traini, Vittorio Cortellessa, Daniele Di Pompeo, Michele Tucci
year: 2023
venue: Empirical Software Engineering 28(1), article 13 (online Nov 2022). Not IEEE TSE as the task brief says.
doi: 10.1007/s10664-022-10247-x
record: crossref:10.1007/s10664-022-10247-x (arxiv:2209.15369 v2)
fulltext: https://arxiv.org/abs/2209.15369 (v2, accepted version)
local: /home/tux/graphlab/papers/r7-trust/2022-traini-steadystate.pdf sha256:04a8f4845aa893e7456c456fc9c16539e82da9b967275a0592d0148bd8952daa
read: partial
read_parts: [abstract, §1, §3 (RQ1-RQ4 design), §5.1 RQ1 results, §5.2-5.3 summaries and the numbers quoted below; §4 data collection and §5.4-5.5 skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [barrett-2017-warmup, kalibera-2013-rigorous, laaber-2019-microbenchmarking]
cited_by: []
```

**Problem and contract.** Do JMH microbenchmarks reach steady state, and do developers'
warm-up settings (or JMH dynamic reconfiguration) pick its start well? 586 benchmarks from
30 Java systems, 10 forks each (5,860 time series). Steady state found per fork with
Barrett's changepoint method (PELT).

**Results, with their conditions.**
- § 5.1, Fig. 6: 89.1% of forks reach steady state (69% JCTools to 98.9% cantaloupe); no
  benchmark has all forks non-steady; 43.5% of benchmarks are inconsistent (mixed forks);
  per system, steady benchmarks range 20% (JCTools) to 95% (rdf4j).
- § 5.3 (RQ3): developer settings overestimate warm-up in 48% of forks (median error 33 s)
  and underestimate it in 32%; 57% of underestimated forks give potentially misleading
  results (RPD >= 5% per the text).
- § 5.2, Fig. 12: more forks (processes) reduce the deviation caused by non-steady forks.

**Limits.** JIT warm-up; microbenchmarks of seconds; steady state defined by one detector.

**Takeaways for Everygraph.** Our Rust kernels have no JIT, but they do warm up (page
cache, allocator, thread pool, drive state). The JVM findings do not transfer directly;
the method does: record every in-process iteration and check, once per case, that the
counted ones are steady (no changepoint at the start), rather than trusting `warmup = 1`.
More processes rather than more iterations is the cheaper fix (Fig. 12; Kalibera-Jones).

**Safe claims and do-not-claim.** Safe: "43.5% of 586 JMH benchmarks had forks with mixed
steady-state behaviour (Traini et al. 2023)". Do not apply its warm-up numbers to AOT code.

**Citation leads.** Traini et al. 2024, AI-driven Java performance testing (arXiv
2408.05100, ASE 2024 per the search snippet); arXiv 2506.04204 (kernel-based steady-state
detection); arXiv 2611.16566 (recommending steady-state detectors, 2026); Laaber et al.
(dynamic reconfiguration).

**Decision proposed.** monitor; adopt only the one-time steady-state check per case.

## tschand-2025-mlperf-power

```yaml
title: "MLPerf Power: Benchmarking the Energy Efficiency of Machine Learning Systems from µWatts to MWatts for Sustainable AI"
authors: Arya Tschand, Arun Tejusve Raghunath Rajan, Sachin Idgunji, et al. (28 authors), Vijay Janapa Reddi
year: 2025
venue: HPCA 2025
arxiv: 2410.12032
record: arxiv:2410.12032 (v2)
fulltext: https://arxiv.org/pdf/2410.12032
local: /home/tux/graphlab/papers/r7-trust/2025-tschand-mlperf-power.pdf sha256:865ab1673906550ab1500f93132c4761666581c94bc96e84ab75664f27598ec2
read: partial
read_parts: [abstract, §III measurement methodology (power analyzers, software telemetry, sampling and duration rules, reporting format), §V accuracy-target results (Fig. 9)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Problem and contract.** A benchmark rule set for energy efficiency across devices from
microcontrollers to clusters, with results that others can audit.

**How it works.** Edge and single systems: AC wall power through a SPEC-approved power
analyzer (e.g. Yokogawa WT310) read by SPEC PTDaemon, with range settings for accuracy;
large systems: documented software telemetry with stated accuracy and calibration. At least
60 s of power data per scenario; a standard log format; review of every submission.
Energy is always reported with the quality target reached (e.g. 99% vs 99.9% accuracy).

**Results, with their conditions.** 1,841 submissions analysed; raising the accuracy target
(BERT 99% → 99.9%) changes energy efficiency markedly (Fig. 9); not re-derived here.

**Limits.** ML workloads; the rules assume hardware meters for anything not at cluster
scale.

**Takeaways for Everygraph.** For m9-17 and m8-03: (1) energy claims need a wall meter
or documented telemetry with its accuracy; RAPL on this AMD host does not meet that
(schone-2021-zen2); (2) report energy only beside the quality reached (for us: modularity,
or PageRank residual), as MLPerf ties energy to the accuracy target; (3) a minimum
measuring window (60 s) — our short kernels would need repeated runs inside one window.
The honest default for 0.1 is CPU-seconds and GiB·s, and no energy number.

**Safe claims and do-not-claim.** Safe: "MLPerf Power requires calibrated meters at the
wall for single systems and ties energy to a quality target." Do not cite it for graph
workloads' energy behaviour.

**Citation leads.** SPEC Power methodology; Green500 measurement rules; Raffin & Trystram.

**Decision proposed.** adopt the reporting rules (quality beside energy; meter or nothing).

## uta-2020-reproducible

```yaml
title: Is Big Data Performance Reproducible in Modern Cloud Networks?
authors: Alexandru Uta, Alexandru Custura, Dmitry Duplyakin, Ivo Jimenez, Jan Rellermeyer, Carlos Maltzahn, Robert Ricci, Alexandru Iosup
year: 2020
venue: USENIX NSDI 2020, pp. 513–527
arxiv: 1912.09256
record: s2:bb6df03d12603f5a679b37085da7d4b8fa1ec50c (DBLP conf/nsdi/UtaCDJRMRI20)
fulltext: https://www.usenix.org/system/files/nsdi20-paper-uta.pdf
local: /home/tux/graphlab/papers/r7-trust/2020-uta-cloud-reproducible.pdf sha256:bcf35c16ee89e6374bc556cd89627793d39f1c779a25146e179f2da719d5dcd3
read: partial
read_parts: [abstract, §1, §2 survey and Fig. 1–3, §3 findings F3.1–F3.3 and EC2 token bucket, §4 findings F4.1–F4.4 and CONFIRM (Fig. 13), §5 F5.1–F5.5, §7]
retrieved: 2026-11-30
area: r7-trust
cites: [maricq-2018-variability]
cited_by: []
```

**Problem and contract.** Do cloud network variability and provider QoS policies make
big-data (Spark) results irreproducible, and how many repetitions are needed?

**How it works.** Survey of 44 cloud-based papers (NSDI, OSDI, SOSP, SC 2008–2018). One week
of bandwidth and latency traces on EC2, GCE and a private cloud; over 9 PB moved. Emulation of
eight published bandwidth distributions and of the EC2 token bucket on a 16-node private
Spark cluster; HiBench and TPC-DS; CONFIRM to estimate repetitions.

**Results, with their conditions.**
- Over 60 % of surveyed papers do not say how many repetitions or which statistic; of those
  that report a mean or median, 37 % report variation; 76 % of well-specified ones use ≤ 15
  repetitions (§2).
- 3- and 10-run medians often fall outside the 95 % CI of 50 runs (Fig. 3).
- EC2 c5.xlarge: full-speed transfer is throttled to about 1 Gbps after about ten minutes
  (token bucket, §3); from August 2019 some "10 Gbps" instances got 5 Gbps NICs (F5.2).
- HiBench K-Means and TPC-DS: 70 or more repetitions for a 95 % CI within 1 % of the median
  (§4, Fig. 13).
- Token-bucket state left by earlier runs changes later runs; such variation breaks iid and
  stationarity (F4.4, F5.4).

**Limits.** Network only; CPU, memory and disk variation were held out by emulation. Spark
on 2019 clouds; provider policies change. CONFIRM counts depend on the chosen error bound.

**Takeaways for Everygraph.**
1. m8-03 cloud runs: publish instance type, region, date; run a baseline micro-benchmark
   (CPU, disk read bandwidth) before each session and compare it to the previous one; fresh
   VM per session or rest between runs; randomized order (we have --interleave). Cost: small.
2. By analogy (my inference, not tested in the paper): cloud block volumes and burstable
   instances also use credit buckets. A single-node graph run that reads a map from a
   network volume can hit the same state-dependent slowdown. Test: read the map 20 times in
   a row on the chosen volume and look for a step down.
3. Report the repetition count and a CI with every cloud number (our harness does).

**Safe claims and do-not-claim.** Safe: "cloud QoS mechanisms (token buckets) make run order
and history matter (Uta et al. 2020)". Do not generalise their 70-repetition figure to our
single-node kernels.

**Citation leads.** CONFIRM (Maricq et al. OSDI 2018, maricq-2018-variability); Ballani et
al. 2011 bandwidth distributions; Leitner and Cito 2016 (cloud benchmark variability).

**Decision proposed.** adopt for the m8-03 cloud protocol.

## vanderkouwe-2018-crimes

```yaml
title: "Benchmarking crimes: an emerging threat in systems security"
authors: Erik van der Kouwe, Dennis Andriesse, Herbert Bos, Cristiano Giuffrida, Gernot Heiser
year: 2018
venue: arXiv preprint (cs.CR), v1 8 Jan 2018. Venue version (not read) - "SoK: Benchmarking flaws in systems security", IEEE EuroS&P 2019, pp. 310-325, doi 10.1109/EuroSP.2019.00031 (author order there: van der Kouwe, Heiser, Andriesse, Bos, Giuffrida)
arxiv: 1801.02381
record: arxiv:1801.02381; venue: crossref:10.1109/EuroSP.2019.00031 (s2:7f1902f4599287119f2fb49f1c507f4a48777dd8)
fulltext: https://arxiv.org/abs/1801.02381 (v1, the only arXiv version)
local: /home/tux/graphlab/papers/measurement/2018-vanderkouwe-benchmarking-crimes.pdf sha256:915270be60890682599c67c62abd8e9960a394bfdc950b5425aad0ad58af8e63
read: full
read_parts: [§I–VIII main text read (round 2, 2026-11-30: §V impact, §VI recommendations, §VII limitations added); Appendix A per-paper notes skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [hoefler-2015-benchmarking, mytkowicz-2009-wrongdata]
cited_by: [raasveldt-2018-fair]
```

**Problem and contract.** A taxonomy of 22 "benchmarking crimes" in six groups (A
selective benchmarking, B improper handling of results, C wrong benchmarks, D improper
comparison, E omissions, F missing information) and a survey of 50 systems-security
defense papers from USENIX Security, S&P, CCS and NDSS, sampled from 2010 and 2015.

**How it works.** Two reviewers classify each paper/crime pair as not applicable,
committed, underspecified or clean. Crimes that matter to a benchmark harness:
A2 subsetting without justification; A3 selective data set hiding deficiencies;
B1 microbenchmarks representing overall performance; B3 creative overhead accounting
(percentage points; 5 s -> 20 s is 300% not 75%); B4 no indication of significance;
B5 incorrect averaging across benchmark scores; C3 same data set for calibration and
validation; D1 no proper baseline; D3 unfair benchmarking of competitors; E3 false
positives/negatives not tested; F1 missing platform; F2 missing software versions;
F4 relative numbers only.

**Results, with their conditions.** Table III: crimes apply or are underspecified in 30% of
applicable paper/crime pairs in both years (77/255 in 2010, 179/596 in 2015); "an average
of five benchmarking crimes" per paper (abstract). B4 is the most common: 13 of 16 (81%)
2010 papers and 25 of 34 (74%) 2015 papers; "38 out of 50 papers (76%)" overall. A2: 24 of
33 (73%) in 2015.

**Limits.** Security defenses (overhead measurements), not engines; small sample; crime
names and numbering may differ in the EuroS&P version (not checked).

**Takeaways for Everygraph.** Crimes our plan still risks:
1. C3 in our own gate: `report --compare --write-deltas` sets delta from one A/A comparison,
   and the same A/A data then shows the gate passes. Validate delta on A/A runs not used
   to set it (held-out A/A).
2. E3 for the gate itself: its false-positive and false-negative rates are not measured.
   Add seeded slowdowns (e.g. an env-controlled extra pass of known cost in a test
   kernel) and held-out A/A runs; report FP and minimal detectable slowdown per case.
3. A2/A3: the headline spec picks graphs and kernels; state why, and keep weak cases
   (where we lose) in public tables (m8-03).
4. B1: kernel-only times quoted as tool speed; report load/build and end-to-end next to them
   (already in the m8-03 protocol).
5. B5/F4: ratios averaged with a geometric mean only, always next to absolute times.
6. F1: the fingerprint lacks EPP, scaling driver, drive firmware and temperatures.

**Safe claims and do-not-claim.** Safe: "lack of significance indication was the most
common crime, in 76% of 50 security papers (van der Kouwe et al. 2018)". Do not cite the
arXiv numbers as the EuroS&P SoK's numbers without checking that version.

**Citation leads.** The EuroS&P 2019 SoK (read it for final numbers); Heiser's
"Systems benchmarking crimes" web page (2010, the origin); Hoefler-Belli 2015.

**Decision proposed.** adopt as a checklist for m3-12 and m8-03, with C3 and E3 applied to
the regression gate.

**Round 2 (2026-11-30), full read.** §V: C3 ("same dataset for calibration and
validation") is rated "very serious" but too rare in their sample to judge its impact; E3
("false positives/negatives not tested") is "potentially a major issue". Both crimes are
defined for security-defense evaluations. Our use of them for the regression gate is by
analogy: our δ is calibrated and validated on the same A/A data, and the gate's false
alarm rate was never measured. The analogy supports the fix (held-out A/A runs), not a
number.

## vokhmintsev-2026-bitwise

```yaml
title: "Bitwise Reproducibility as an Incomplete Correctness Signal: A Structural Audit for Parallel Spectral GCMs"
authors: Dmitrii Vokhmintsev
year: 2026
venue: EarthArXiv preprint v1 (2026-06-30), not peer-reviewed
doi: 10.31223/X5FF5T
record: crossref:10.31223/x5ff5t
fulltext: https://eartharxiv.org/repository/object/13757/download/24129/
local: /home/tux/graphlab/papers/r7-trust/2026-vokhmintsev-bitwise-incomplete.pdf sha256:14cd3c2b97690c1652368526514c9b61a7f12e7de99f54a4551b0295e7625c84
read: abstract
read_parts: [cover sheet, abstract]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Problem and contract.** A checksum match on a short run is an inductive test of bitwise
reproducibility; it does not guarantee identity on longer runs. The author states four
source-level conditions (deterministic inner reductions, fixed-order outer reduction,
per-iteration state isolation, disjoint per-thread writes) under which output is
bit-identical for any thread count and run length, and audits a climate model against them.

**Limits.** Single author, not peer-reviewed, AI-assisted writing disclosed; one legacy
code. Low weight.

**Takeaways for Everygraph.** The point stands without the paper: our determinism suite
tests hashes on small graphs (inductive), and the rules R4–R6 of `sota-numerics.md` are
the structural conditions. Keep both: tests catch regressions, and review checks the rules.
No change.

**Safe claims and do-not-claim.** Do not cite as evidence; cite only as a stated argument.

**Citation leads.** Companion preprints (JPDC, JAMES submissions) — not chased.

**Decision proposed.** reject as evidence (weak source); kept as a negative-view check.

## wei-2018-singularity

```yaml
title: "Singularity: Pattern Fuzzing for Worst Case Complexity"
authors: Jiayi Wei, Jia Chen, Yu Feng, Kostas Ferles, Isil Dillig
year: 2018
venue: ESEC/FSE 2018
doi: 10.1145/3236024.3236039
record: crossref:10.1145/3236024.3236039
fulltext: author copy taken by the earlier review (papers/testing)
local: /home/tux/graphlab/papers/testing/2018-wei-singularity.pdf sha256:a548a6de0fc48ead09940b0c3958d1891c17d2975be33e1a8f67ce3284258331
read: full
read_parts: [all sections: §1–3 (problem, RCG), §4 (pattern optimization), §5 (GP algorithm, fitness, Algorithm 1), §6 implementation (resource measured by instruction counts), §7.1–7.5, §8; related work skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [petsios-2017-slowfuzz]
cited_by: []
```

**Problem and contract.** Find inputs that drive a program to its worst-case running
time, and the *pattern* that scales them, so that the bad case can be built at any size.
Cost = instruction count (deterministic), not wall time.

**How it works.** Inputs are not mutated bytes but small programs, "recurrent computation
graphs" (RCGs, §3): an initial state, update functions applied n times, an output map.
Components come from a typed DSL per input kind; for graphs (Table 4): `emptyGraph`,
`addN`, `addE`, `growE`, `growLoop`, `bridgeE`, `deleteE`, `mergeGraph`, `updateEValue`,
`addCompleteN`. Genetic programming evolves RCGs; fitness is cost at one size n̂ (250
in §7.1); restart after 150 generations without gain. A pattern is accepted if cost fits
the expected worst-case curve with R² > 0.95.

**Results, with their conditions.** §7.1, 3 h per algorithm: worst case reached in 16 of
17 textbook algorithms; Hopcroft–Karp missed (found O(V+E), expected O(E√V)). Table 3
(STAC): 8 of 10 attack vectors; textCrunchr failed because fitness was measured at 1 KB
against a 400 KB budget; airplan3 failed because one evaluation took > 3 min. §7.5: five
confirmed performance bugs, including JGraphT push–relabel max-flow at O(n^5) against an
expected O(n^3), and quadratic `copyOf` in Guava via hash collisions.

**Limits.** Java only; patterns limited by the component library (its own Hopcroft–Karp
failure); fitness at one small size misses size-threshold effects (textCrunchr). The
complexity fit is empirical.

**Takeaways for Everygraph.**
1. Hang rule for readers and kernels: **the oracle for "hangs" is a deterministic work
   counter, not a timeout** (Singularity and SlowFuzz both count instructions). Our fuzz
   runs set no `-timeout`, so libFuzzer's default (1200 s per input) is the only hang
   oracle (`tools/fuzz.sh` l. 23–31). Cheapest test: a per-target work budget (bytes
   decoded, rows emitted, loop iterations) asserted ≤ c × input length, plus
   `-timeout=10` as a backstop. arrow-rs #12495 (2026-11-29: `skip_records` spins forever
   on a page with fewer repetition levels than declared; a byte-flip fuzz hung 6 times in
   36,000 mutations) shows hangs are real in the Parquet path we will wrap.
2. Graph-shaped generators (Table 4) are a ready component list for m3-10's memory
   search and for hostile-but-decodable adjacency (Challenge 6). Sizes must straddle our
   thresholds (spill, 2^16 chunk) — the textCrunchr lesson.
3. Fitting cost against size at three small sizes predicts large-n blow-ups; applied to
   untracked heap this is Challenge 3.1 (not new here; still not built).
Licence: paper only; Singularity code not read.

**Safe claims and do-not-claim.** Safe: "pattern-based search found worst cases in 16 of
17 algorithms in 3 h each, and an O(n^5) max-flow in JGraphT". Do not claim it finds all
worst cases or that our kernels have none.

**Citation leads.** Wise (Burnim et al. ICSE 2009); Badger (Noller et al. ISSTA 2018);
HotFuzz (Blair et al. NDSS 2020); PerfFuzz; Travioli.

**Decision proposed.** adopt the work-counter hang oracle for fuzz targets; defer the
RCG search to m3-10.

**Round 2 (2026-11-30), full read.** §6: Singularity measures resource use "by counting
the number of executed instructions rather than measuring absolute running time, as the
latter strategy is too noisy"; a light version counts only method entries and loop
headers. This is direct support for a deterministic work counter, not wall time, as the
hang oracle in our fuzz targets (synthesis § 4.1, T5).

## wen-2020-memlock

```yaml
title: "MemLock: Memory Usage Guided Fuzzing"
authors: Cheng Wen, Haijun Wang, Yuekang Li, Shengchao Qin, Yang Liu, Zhiwu Xu, Hongxu Chen, Xiaofei Xie, Geguang Pu, Ting Liu
year: 2020
venue: ICSE 2020 (42nd International Conference on Software Engineering)
doi: 10.1145/3377811.3380396
record: crossref:10.1145/3377811.3380396
fulltext: author copy taken by the earlier review (papers/testing)
local: /home/tux/graphlab/papers/testing/2020-wen-memlock.pdf sha256:7e4ecc133142631f41d2fff328244d290c1c8fd961792bb4a679d588dbb5ed3e
read: partial
read_parts: [abstract, §1–2 (motivating CVEs, Fig. 1–2), §3 (algorithm, seed update), §4.1–4.3 (setup, Table 1, Table 2 summary)]
retrieved: 2026-11-30
area: r7-trust
cites: [lemieux-2018-perffuzz, petsios-2017-slowfuzz]
cited_by: []
```

**Problem and contract.** Find inputs that make a C/C++ program use too much memory:
uncontrolled recursion (stack), uncontrolled memory allocation (heap size from input),
and leaks. Coverage-guided fuzzers miss these because a bigger allocation or a deeper
recursion often takes no new branch.

**How it works.** LLVM instrumentation adds edge coverage plus memory feedback: for each
edge, the maximum stack depth reached and the heap bytes allocated (malloc, calloc,
realloc, new) up to that edge (§3.1–3.2). A child input is kept if it gives new coverage
**or** raises a per-edge memory maximum (Algorithm 1, lines 9–17). Bugs are detected by
ASan (stack overflow), `allocator_may_return_null` (huge allocations) and LSan (§4.1).
Motivating case (Fig. 2, CVE-2018-4868, exiv2): `DataBuf data(subBox.length)` — a length
field from the file used as an allocation size "without checking".

**Results, with their conditions.** 14 programs (nm, cxxfilt, readelf, nasm, flex,
yaml-cpp, mjs, openjpeg, jasper, exiv2, bento4, libming, libsass, yara), 24 h per run,
5 repetitions, Xeon E5-1650 v3, 16 GB (§4.1). Table 1: 2009 unique memory-consumption
crashes, +40.5% to +98.1% over AFL, AFLFast, PerfFuzz, FairFuzz, Angora and QSYM; 72 of
102 Â12 values above 0.71. Table 2: 34 known vulnerabilities; MemLock best on 25; about
5.4 h per vulnerability on average, 2.07× to 3.76× faster than the others. Abstract: 15
new CVEs; inputs use about 150× more memory.

**Limits.** "Unique crashes" is the metric Klees et al. warn about (dedup by stack). Five
trials, not 30. C/C++ only; heap counted at allocation sites, so a Rust `Vec` that grows
by doubling looks like many sites. Time and CPU work are not targets.

**Takeaways for Everygraph.**
1. Rule R-alloc (all readers): **no allocation from a size the input declares before the
   bytes that justify it are read**; or bound it by bytes already read. This is
   MemLock's class. Our state: libFuzzer `-malloc_limit_mb=64` on every target
   (`tools/fuzz.sh` l. 30) catches a single large request; the zstd-window test
   (`ingest/tests/heap_peak.rs`, `zstd_frames_that_declare_a_large_window_do_not_get_it`)
   pins ruzstd's 128 MiB reservation. A growth loop of many small allocations (a `Vec`
   pushed from a declared count) is **not** caught by `malloc_limit`; it is caught only by
   `-rss_limit_mb=2048`, which is far above any input size. Cheapest test: in each fuzz
   target, wrap the call in the counting allocator and assert peak heap ≤ c × input
   length + constant (c chosen per format; 16 for text matches `expansion_cap`).
2. MemLock's seed rule (keep inputs that raise a memory maximum) is the fitness for
   m3-10's search (Challenge 3); counting allocator bytes, never RSS.
3. Parquet (m2-06): arrow-rs issues #9874, #11954 (2026) are this exact class — Thrift
   list sizes and `num_children` used in `Vec::with_capacity` before validation. Our
   wrapper must not rely on the crate version alone; see zheng-2023-rust.

**Safe claims and do-not-claim.** Safe: "memory-usage feedback finds allocation-size bugs
that coverage feedback misses (MemLock, 14 C/C++ programs, 24 h × 5)". Do not quote the
40.5% as a general fuzzer ranking.

**Citation leads.** MemFuzz (Coppik et al. 2019); Klees et al. CCS 2018; "Evocatio" and
later memory-guided fuzzers; CWE-789 (memory allocation with excessive size value).

**Decision proposed.** adopt rule R-alloc and the per-target heap/input-ratio assertion;
experiment with memory-max seed retention in m3-10.

## xie-2025-fprev

```yaml
title: Revealing Floating-Point Accumulation Orders in Software/Hardware Implementations
authors: Peichen Xie, Yanjie Gao, Yang Wang, Jilong Xue
year: 2025
venue: 2025 USENIX Annual Technical Conference (USENIX ATC '25), 1425–1440 (pages from the PDF footers)
doi: none (USENIX open proceedings)
record: s2:63a8bad61a68430527444f9b38aa60376bd44b88 (DBLP conf/usenix/XieGWX25; arXiv 2411.00442)
fulltext: https://www.usenix.org/conference/atc25/presentation/xie
local: /home/tux/graphlab/papers/numerics/2025-xie-fprev.pdf sha256:f037983610150703496b9dce33454f2939b7a3a504e7561027601ac87c305399
code: https://github.com/peichenxie/FPRev (not read)
read: full
read_parts: [§1–8, Alg. 1–4, Fig. 1–7, Table 1]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Problem and contract.** Given a black-box accumulation (sum, dot, GEMV, GEMM), recover
its summation tree, so two implementations can be compared and one can be reproduced.

**How it works.** Input of all ones with one +M and one −M at positions i and j, M large
enough that (n−2)+M = M. The output counts the ones not absorbed by ±M, which equals n
minus the leaf count of the subtree rooted at the lowest common ancestor of i and j
(§4, Table 1). From all l_{i,j} the tree is rebuilt by merging subtrees in order of l
(BasicFPRev, Θ(n²·t(n))). FPRev (§5) solves subproblems recursively, Ω(n·t(n)) to
O(n²·t(n)), and models multi-term fused adders (Tensor Cores) as multiway nodes.

**Results, with their conditions.**
- NumPy 1.26 sum (float32) has the same tree on Xeon E5-2690 v4, EPYC 7V13, Xeon Silver
  4210: sequential for n < 8, 8-way strided + pairwise for 8 ≤ n ≤ 128 (§6.1, Fig. 1).
  NumPy GEMV differs by CPU: 2-way on the first two, sequential on the 40-core one (Fig. 3).
- PyTorch 2.3 sum is identical on V100/A100/H100; fp16 GEMM on Tensor Cores is a 5-, 9-,
  17-way tree on V100, A100, H100 (§6.2, Fig. 4).
- Time (Xeon E5-2690 v4, Python driver): FPRev about 1 s at n = 8,192 for NumPy sum,
  BasicFPRev > 100 s; at n = 256, 13×, 32×, 82× faster than BasicFPRev for dot, GEMV,
  GEMM (§7.2–7.3).
- Limits (§8.1): float32 accumulators cap n at 2^24 + 1; low-range formats need scaled
  inputs.

**Limits.** Only trees, not FMA contraction or compensated sums; assumes a deterministic
implementation per call (a schedule-dependent sum gives a different tree per run, which
the tool can detect but not describe).

**Takeaways for Everygraph.**
1. Already built: `order_probes_reveal_the_specified_summation_tree`
   (crates/everygraph-determinism/tests/suite.rs l. 378) applies the ±M probe to the edge
   map's scan at every grid configuration and compares to the specified tree. That covers
   R15b for `scan`. Gap to check: the probe uses a path graph with unit weights; per-node
   pull sums over a hub's list crossing decode-batch and I/O-buffer boundaries (the
   sota-numerics challenge 7 case) need a probe on a star or a heavy hub, in the
   streamed regime at two budgets.
2. Cost guidance: O(n²) probe calls; n = 300–1,000 in CI is fine (FPRev: ~1 s at 8,192
   for a cheap sum).
3. Their finding that GEMV order changes with core count is the same failure mode as a
   chunk-dependent reduction: cite it when explaining why R4 forbids thread-dependent
   reduction trees.

**Safe claims and do-not-claim.** Safe: "the ±M masked-input method recovers the exact
summation tree of a black-box sum (Xie et al. 2025)". Do not claim FPRev proves
determinism: it reveals one run's tree.

**Citation leads.** Fasi et al. and Li et al. on Tensor Core arithmetic (their [9, 18]);
Villa et al. CUG 2009; FPRev repository.

**Decision proposed.** adopt (done for scan); experiment: add a hub-list probe in the
streamed regime at two budgets.

## xu-2021-rust-cves

```yaml
title: "Memory-Safety Challenge Considered Solved? An In-Depth Study with All Rust CVEs"
authors: Hui Xu, Zhuangbin Chen, Mingshen Sun, Yangfan Zhou, Michael R. Lyu
year: 2021
venue: ACM TOSEM 31(1), 2022 (preprint 2021)
doi: 10.1145/3466642
arxiv: 2003.03296
record: arxiv:2003.03296 (v6); crossref:10.1145/3466642
fulltext: https://arxiv.org/pdf/2003.03296
local: /home/tux/graphlab/papers/r7-trust/2021-xu-rust-cves.pdf sha256:ae1f0fc7a0fef0fcfb6b0b48c5c06059e9ade149d2d7a6dd713035ac688ff16b
read: partial
read_parts: [abstract, §1, §3 (dataset), §4 Table 1 (culprits × consequences), §5 categories]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [bae-2021-rudra]
```

**Problem and contract.** Does Rust keep its memory-safety promise in practice? 186
memory-safety bug reports: all Rust CVEs to 2020-12-31 plus std-lib and other reports.

**How it works.** Manual analysis of each bug: culprit pattern × consequence (Table 1).

**Results, with their conditions.** Every memory-safety bug needs unsafe code; many are
"mild soundness issues" that only make unsafe outcomes possible from safe code (abstract).
Culprit counts (Table 1): insufficient bound of generic 36 (mostly missing Send/Sync
bounds → use-after-free/data races); bad drop at normal block 22; bad function signature
17; bad drop at cleanup block (panic unwinding) 13; unsoundness by FFI 12; boundary check
12; generic vulnerable to a specific type 10; no special-case handling 9; unsound trait 6;
arithmetic overflow 5; exception handling 4.

**Limits.** Data to 2020; CVE-filed bugs only, biased to libraries; manual labels.

**Takeaways for Everygraph.** Our unsafe code is concentrated: SIMD decoders
(`everygraph-format/src/adjacency/simd.rs`, 68 occurrences of `unsafe`), mmap pages
(`everygraph-io/src/pages.rs`), the edge-map sources (`unsafe trait Source`), the counting
allocator. The classes that apply to it: **boundary checks and arithmetic overflow** in
decoders fed by file bytes (the fuzz targets and Miri address them); **drop on the cleanup
path** (a panic between `set_len` and initialization) in any code that builds buffers with
uninitialized memory. Generic Send/Sync bounds matter little: we have no public generic
containers with `unsafe impl Send/Sync` (grep, 2026-11-30). Cheapest action: a review
checklist line in CONTRIBUTING for unsafe blocks: "what if a panic unwinds here?", and a
`panic = "abort"`-independent test that triggers a panic inside each decoder callback.

**Safe claims and do-not-claim.** Safe: "all Rust memory-safety CVEs to 2020 involved
unsafe code." Do not claim safe Rust code cannot have memory bugs through an unsound
dependency.

**Citation leads.** RUDRA (SOSP 2021); Qin et al. PLDI 2020; Evans et al. ICSE 2020; RustSec
database; rust-fuzz trophy case.

**Decision proposed.** monitor — our policy (documented unsafe blocks, Miri, fuzzing) fits
the classes found; add the panic-path checklist line.

## yan-2025-graphfuzz

```yaml
title: "GraphFuzz: Automated Testing of Graph Algorithm Implementations with Differential Fuzzing and Lightweight Feedback"
authors: Wenqi Yan, Manuel Rigger, Anthony Wirth, Van-Thuan Pham
year: 2025
venue: arXiv preprint (Feb. 2025; no venue found)
arxiv: 2502.15160
record: arxiv:2502.15160
fulltext: https://arxiv.org/pdf/2502.15160
local: /home/tux/graphlab/papers/testing/2025-yan-graphfuzz.pdf sha256:0440cc0bc2428f71ee4ad9718ff85502ffe0d9b1c0c08a202f1acdc9bce8b6ac
read: full
read_parts: [§1–9; Tables 1, 3, 4; Findings 1–5; Appendix A table of bugs not read]
retrieved: 2026-11-30
area: r7-trust
cites: [klees-2018-fuzzing]
cited_by: []
```

**Problem and contract.** Find logic bugs and crashes in graph-algorithm implementations
(NetworkX, igraph) by differential fuzzing: the same problem solved by two or more
implementations (e.g. Bellman–Ford, Goldberg–Radzik, Dijkstra) must agree.

**How it works.** A graph mutator over a corpus; variants differ in what makes a mutated
graph "interesting" and enter the corpus: code coverage (`cov`), algorithm-specific output
features (`algo`: e.g. number of SCCs and size of the largest, bucketed MST weight),
both (`combo`), or nothing (`none`, pure mutation without corpus growth).

**Results, with their conditions.** 18 algorithms, 9 problems (Table 1), 2 h × 5 trials,
AWS 16 vCPU/32 GB. Coverage plateaus within minutes at 95–100% of reachable lines with
corpora of 2–9 graphs (§ 3.4.1, Finding 1). Speed-up to find each of six bugs over `cov`
(Table 3, means): `algo` 5.7–68× on five bugs and 4,493× on one bug from a single-vertex
seed corpus; with a 10-graph seed corpus `algo` gives 8–822×. `none` beats `cov` (900×
higher throughput, Table 4) but loses to `algo` and `combo` (Finding 4). 24 h campaign on
26 problems: 18 more bugs (3 logic, 15 crashes); bugs in 22 of 26 problems (Finding 5).
Bugs live in corner cases: zero-weight cycles, self-loops, missing nodes.

**Limits.** Python libraries with small graphs; few trials; the 4,493× figure is one bug in
one setup and should not be quoted as typical. Differential mode needs two implementations.

**Takeaways for Everygraph.**
1. **Output features as corpus feedback.** Our oracle draws graphs from a fixed corpus and
   proptest strategies; nothing keeps a graph because its *output* is new. A cheap
   "output-signature" corpus (WCC count and largest size, max core, BFS depth, triangle
   total bucketed, ExactSum PageRank residual bucket) grown nightly would add the diversity
   GraphFuzz shows matters. Where: `crates/everygraph-oracle` nightly, beside m3-16.
   Cost: ~150 lines. Cheapest test: does the signature corpus re-find the six `toy.rs`
   seeded bugs faster than the fixed corpus, at equal wall time (≥ 10 trials, Klees)?
2. Coverage-guided fuzzing of kernels is not worth it (Finding 1); keep cargo-fuzz for
   parsers and decoders, where coverage does pay.
3. Zero-weight edges and cycles are a known bug class: see mcconnell-2011-certifying for
   the checker gap they open in our SSSP invariant.

**Safe claims and do-not-claim.** Safe: "for graph algorithms, coverage saturates with
fewer than 10 graphs, and output-based feedback found the same bugs faster in that study."
Do not say "4,000× faster" without "for one bug, from a one-vertex corpus".

**Citation leads.** GSlicer; Gamera; Klees et al.; NetworkX issue on Goldberg–Radzik;
"Neo4j graph algorithms infographic" categories; MemLock (memory feedback).

**Decision proposed.** experiment — output-signature corpus in the nightly oracle.

## zhao-2026-replication

```yaml
title: Do Coverage and Mutation Scores of LLM-Generated Test Suites Correlate with Their Effectiveness? (Replicability Study)
authors: Junda Zhao, Shurui Zhou, Eldan Cohen
year: 2026
venue: ISSTA 2026 (PACMSE 3(ISSTA), art. ISSTA002)
doi: 10.1145/3832093
record: crossref:10.1145/3832093 (arxiv:2607.22880v1)
fulltext: https://arxiv.org/pdf/2607.22880
local: /home/tux/graphlab/papers/r7-trust/2026-zhao-mutation-replication.pdf sha256:9ee979180b0f82d76328c34066360eaa69ad1877bfb08cef7a699285988857e7
read: partial
read_parts: [abstract, §1, §3.1-3.3 (RQs, subjects, models), RQ1-RQ3 summaries, §7 discussion head, §8 threats, §9]
retrieved: 2026-11-30
area: r7-trust
cites: [just-2014-mutants]
cited_by: []
```

**Why this one (item 15).** It is a 2026 replication of the two *negative* results on proxy
metrics - Inozemtseva & Holmes (coverage) and Papadakis et al. (mutation score vs real faults,
both showing correlations shrink once suite size is controlled) - in the setting that now
matters to us: tests written by LLMs. Everygraph's tests are largely written by LLM agents.

**Problem and contract.** For LLM-generated unit test suites, do coverage and mutation score
correlate with real-bug detection? Two settings: tests generated from the *fixed* code
(regression setting) and from the *buggy* code (bug-finding setting). Defects4J v3.0 Java
bugs, 11 LLMs (base and reasoning), temperature 0, > 100,000 generated tests (§3, §8).

**How it works.** Replays the two older protocols: correlations (Pearson, Kendall τ) between
suite size, coverage (statement, branch, MC/DC), mutation score (raw, normalised) and
real-bug detection, with and without size control, in three views: combined, intra-model,
inter-model (one point per model) (§3).

**Results, with their conditions.**
- Size is only weakly correlated with mutation score; it is not the dominant confounder here,
  unlike the original studies (RQ1 summary).
- Tests from fixed code: across models, coverage correlates moderately, some criteria
  strongly, with bug detection (RQ2).
- Tests from buggy code: coverage-detection correlations are "uniformly weak" in all views;
  mutation analysis "is not applicable" (RQ2, §1).
- Mutation score vs bug detection: at most moderate combined (Pearson 0.475-0.511 with
  average aggregation, Kendall below moderate), weak within a model, moderate to strong only
  across models (RQ3).

**Limits.** Authors: Java/Defects4J only, one prompt workflow, inter-model view has 11 points,
possible training-data contamination (§8). Mine: unit tests of single methods, far from
oracle-style property tests; I read the summaries, not every table.

**Takeaways for Everygraph.**
1. *Answer to "what a mutation score does not tell" (decision 3).* When tests are written
   from code that may already be wrong, the tests encode its behaviour; mutants are changes
   of that code, so killing them shows *sensitivity to change*, not that the current answer is
   right. Our LLM-written tests are in exactly this position. Hence: mutation score is a
   regression-strength signal; correctness evidence must come from oracles independent of
   the implementation (references, m3-16 relations derived from the semantics spec).
2. *Rule for agents writing tests.* A test's expected values must come from the spec, a
   reference, or a relation - never from running the code under test. Where: CONTRIBUTING.md
   testing section. Cost: one paragraph. Falsifiable: sample 20 recent kernel tests; count
   expected values computed by the code itself.
3. Comparing tools or models by mutation score is meaningful only across many suites
   (inter-model view); per-PR scores carry little information - consistent with
   petrovic-2022-mutation's choice not to show scores.

**Safe claims and do-not-claim.** Safe: "for LLM-generated tests written from buggy code,
coverage did not track real-bug detection, and mutation analysis does not apply (Zhao et al.
2026)". Do not generalise to property-based or differential tests; not studied.

**Citation leads.** Papadakis et al., "Are mutation scores correlated with real fault
detection?" (ICSE 2018); Inozemtseva & Holmes (ICSE 2014); Yang et al.'s LLM test-evaluation
pipeline (cited in §3.4); Chen et al. 2020 ASE "Revisiting the relationship between fault
detection, test adequacy criteria, and test set size" (cited in petrovic-2022-mutation's refs).

**Decision proposed.** adopt (the interpretation rule and the "expected values from outside
the code" rule for agent-written tests).

## zheng-2013-ssd

```yaml
title: Understanding the Robustness of SSDs under Power Fault
authors: Mai Zheng, Joseph Tucek, Feng Qin, Mark Lillibridge
year: 2013
venue: FAST 2013 (11th USENIX Conference on File and Storage Technologies)
doi: none (USENIX open access; https://www.usenix.org/conference/fast13/technical-sessions/presentation/zheng)
record: s2:7c2b7448c867d3db2edebb2280eb3977bb2d67f8 (DBLP conf/fast/ZhengTQL13)
fulltext: USENIX open PDF (copy taken by the earlier review)
local: /home/tux/graphlab/papers/testing/2013-zheng-ssd-power-fault.pdf sha256:42174236846ef0231755a92d7141c79395a6b9543598c827882e72f8220fa52f
read: partial
read_parts: [abstract, §1–3 (failure types Table 1, record format Table 2, serializability checking), §4 setup, §5–5.2 (Tables 4–5, Fig. 7–8)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
```

**Problem and contract.** Do SSDs keep the data they acknowledged when power is cut?
15 SSDs (5 vendors) and 2 HDDs, raw devices, `O_SYNC | O_DIRECT` writes (each write
returns only after a cache flush), noop scheduler.

**How it works.** A custom circuit cuts device power, driven over the serial port so no
software layer is warned. Each written record carries checksum, timestamp, block number,
worker id and operation count (Table 2), so a checker can detect bit corruption, flying
writes, shorn (partial-sector) writes, metadata corruption, dead devices and
**unserializable** writes (a completed synchronous write lost or reordered).

**Results, with their conditions.** More than 3,000 fault cycles; at least 100 per SSD
except SSD#3 (Table 4). Abstract and §5.1: 13 of 15 SSDs failed; every failed device lost
data it had acknowledged. Table 5: unserializable writes on 8 SSDs and HDD#1; bit
corruption on 3; shorn writes on 3 (two "enterprise-class"); one third of SSD#3 lost
after 8 faults; SSD#1 bricked after 136. No flying writes. Fig. 8: serialization errors
per fault range from 0 to about 991 per device.

**Limits.** 2013 consumer and enterprise drives; one workload type for most tests; no
file system on top.

**Takeaways for Everygraph.**
1. Our crash model (`crash_images`, `tests/container.rs` l. 895–980) keeps everything
   before the last sync (`durable` = all ops up to the sync) — it assumes an honest
   flush. Zheng's "unserializable writes" are exactly the violation. Challenge 1e(1)
   ("fates that drop a write before the last sync") is **still open**: the only cases
   are static (a flipped TOC byte, l. 500 and l. 1170).
2. What happens under a lying flush, by the protocol: TOC lost but header on disk → TOC
   hash fails → fallback with a report (spec § 7). A **section** write lost, TOC and
   header on disk → the file opens at the new generation and the section fails its hash
   only at `verify`/use. So the promise "never a mix" holds only with an honest sync;
   with a lying one it is "never a *silent* mix". Test: enumerate, for each commit, images
   where one write before the step-2 sync is Lost/Garbage and later writes are Whole;
   assert open is the new or the older commit, and `verify_all` flags exactly the
   damaged section when it is the new one. Seconds; same harness.
3. Shorn writes below 512 B are covered for the header (cut at every byte) and at three
   cut points for other writes.
Do not try to reproduce power cuts: no rig, no root; this paper is the evidence base.

**Safe claims and do-not-claim.** Safe: "13 of 15 SSDs lost acknowledged writes under
power faults (Zheng et al. 2013)". Do not claim modern drives behave the same; the
sample is 2013 hardware.

**Citation leads.** Zheng et al. "Torturing databases for fun and profit" (OSDI 2014);
Tseng et al. "Understanding the impact of power loss on flash memory" (DAC 2011);
later SSD power-loss studies (2020s).

**Decision proposed.** adopt the lying-flush image set (Challenge 1e(1)) and the
"never a silent mix" wording in spec § 8.

## zheng-2023-rust

```yaml
title: A Closer Look at the Security Risks in the Rust Ecosystem
authors: Xiaoye Zheng, Zhiyuan Wan, Yun Zhang, Rui Chang, David Lo
year: 2023
venue: ACM Transactions on Software Engineering and Methodology 33(2), 1–30
doi: 10.1145/3624738
arxiv: 2308.15046
record: crossref:10.1145/3624738
fulltext: https://arxiv.org/pdf/2308.15046 (v1, 29 Aug 2023)
local: /home/tux/graphlab/papers/r7-trust/2023-zheng-rust-ecosystem-security.pdf sha256:f1b3371c5264f67a50d2e2f8e698f33c547b70f58582c1b610690f7f6b9f7ac5
read: partial
read_parts: [abstract, §3.1–3.3 (data collection from OSV, categorization; Table 1), §4.1 (Table 3), §4.2 locality (Table 7), §5 discussion "Practices towards safer Rust code"]
retrieved: 2026-11-30
area: r7-trust
cites: [xu-2021-rust-cves]
cited_by: []
```

**Problem and contract.** What kinds of vulnerabilities are disclosed in crates.io
packages, how long they live, where in the code they sit (safe or unsafe), and how they
are fixed. Data: OSV advisories 2014-11-11 to 2022-05-24 (776 collected, 433 unique Rust
vulnerabilities, 300 repositories, 218 fix commits).

**How it works.** CWE ids and RustSec categories mapped to 17 types via Software Fault
Patterns (Table 1); "Resource Management" = CWE-400, 404, 459, 672, 674, 770, 774, 772,
789 ↔ RustSec "denial-of-service". Fix commits located with git blame; vulnerable lines
mapped to safe/unsafe functions and blocks.

**Results, with their conditions.** Table 3 (360 categorized): memory management 40.0%,
memory access 39.2%, synchronization 20.6%, tainted input 12.8%, **resource management
40 (11.1%)**, exception management 10.6%. Median 693 days from introduction to
disclosure (§4.1). Table 7: resource-management fixes touch **no unsafe functions or
blocks**; §5: 86.67% of tainted-input and resource-management vulnerabilities are in
safe code.

**Limits.** Advisory-based: only what maintainers chose to report. Many projects do not
file advisories for panics or DoS. Example: arrow-rs's SECURITY.md (read 2026-11-30)
says panics, crashes and infinite loops on malformed input are "generally considered a
bug, not a security vulnerability". So advisory counts undercount DoS. Data ends May 2022.

**Takeaways for Everygraph (decision 3, Parquet/Arrow).**
1. RustSec record: `arrow` has 3 advisories (RUSTSEC-2021-0116/0117/0118, 2021: Binary,
   Decimal, FixedSizeBinary arrays without bound checks, out-of-bounds reads in safe code,
   fixed in 6.4.0); `parquet` has one (RUSTSEC-2026-0595, 2026-11-23: bloom filters
   written as plaintext in encrypted files; we do not encrypt; patched 58.4.2 for our
   58.x line). GitHub advisory DB: the same three for `arrow`, none for `arrow-ipc`,
   `arrow-buffer`, `arrow-array`, `arrow-data`. OSS-Fuzz has Arrow C++ only (project
   `arrow`), no arrow-rs project; arrow-rs has no fuzz directory (#5332, #9742 open).
2. The issue tracker shows the real record: 37 issues with "parquet" and "panic" in
   the title (2021–2026; some are writer bugs, many are malformed-input reads; GitHub
   search 2026-11-30); in 2026 alone: unchecked
   Thrift list sizes and footer counts in `Vec::with_capacity` (#9874, #11954), varints
   > 10 bytes wrapping (#12099), RLE run length overflow (#11516), a footer metadata
   length larger than the file (subtract overflow, #11690), dictionary indices out of
   range (#9434, #11689), and an **infinite loop** in `skip_records` (#12495, open);
   arrow-ipc zero-fills a declared 44 TB body before reading (#10921, open).
3. So our Parquet wrapper (m2-06) must bound by itself: (a) footer length ≤ file length
   and ≤ a cap before decoding metadata; (b) metadata decoded under `catch_unwind` (panic
   is the crate's documented failure mode) and converted to `InvalidInput`; (c) every
   column chunk's offset+length inside the file before reading; (d) uncompressed page
   size and row counts checked against the budget before allocation; (e) a work bound
   (rows and values produced ≤ c × bytes read) as the hang oracle; (f) run the reader in
   the counting-allocator fuzz target with `-malloc_limit_mb` and a `-timeout`. Pin
   parquet ≥ the release that closes #11954 and #9874 (version not checked here).
Cost: a wrapper of a few hundred lines; one fuzz target. Alternative: our own minimal
Parquet subset reader (much more work; no).

**Safe claims and do-not-claim.** Safe: "in crates.io advisories 2014–2022, DoS
(resource management) vulnerabilities were 11% and sat in safe code (Zheng et al. 2023,
Tables 3, 7)". Do not use advisory counts as a measure of a crate's robustness to
hostile input.

**Citation leads.** Xu et al. TOSEM 2021 (Rust CVEs); Li et al. TSE 2024 "Understanding
and detecting real-world safety issues in Rust" (110 panic errors); Ni et al. PanicFI
(arXiv 2408.03262); RustXec (MSR 2026); arrow-rs issues #5332, #9742, #10747.

**Decision proposed.** adopt wrapper rules (a)–(f) in m2-06; monitor arrow-rs fuzzing.

**Round 2 (2026-11-30), checked by the lead.** Table 3 re-read: "Resource Management" is
40 of 360 categorized vulnerabilities (11.11%); §5: "86.67% of the tainted input and
resource management vulnerabilities reside in safe code". The synthesis now says
"resource-management (the DoS class)" instead of "DoS", and "86.67% in safe code" instead
of "all". arrow-rs re-read the same day at commit 76d0ac0b: issues #10921 (arrow-ipc
zero-fills a declared 44 TB block body, open), #12495 (parquet `skip_records` loops
forever, open), #5332 and #9742 (fuzz tests requested, open); no fuzz directory at the top
level; SECURITY.md classes "panics, crashes, or infinite loops" from malformed input as
bugs, not vulnerabilities. T6 is now checked at the source by the lead.

## zhou-2021-foundationdb

```yaml
title: "FoundationDB: A Distributed Unbundled Transactional Key Value Store"
authors: Jingyu Zhou, Meng Xu, Alexander Shraer, Bala Namasivayam, Alex Miller, Evan Tschannen, Steve Atherton, Andrew J. Beamon, Rusty Sears, John Leach, Dave Rosenthal, Xin Dong, Will Wilson, Ben Collins, David Scherer, Alec Grieser, Young Liu, Alvin Moore, Bhaskar Muppana, Xiaoge Su, Vishesh Yadav
year: 2021
venue: SIGMOD 2021, 2653-2666
doi: 10.1145/3448016.3457559
record: crossref:10.1145/3448016.3457559
fulltext: local copy in the testing corpus (source recorded in docs/research/sota-testing.md)
local: /home/tux/graphlab/papers/testing/2021-zhou-foundationdb.pdf sha256:ce786e9965dbc04f3e5ae1d57d6a895ee2dafb1b89f8f9c82355502895562b26
read: partial
read_parts: [§1 contributions, §4 (simulation testing, Fig. 6), §6.2 (lessons on simulation)]
retrieved: 2026-11-30
area: r7-trust
cites: [groce-2012-swarm]
cited_by: []
```

**Problem and contract.** Test a distributed transactional store whose bugs can silently
corrupt data. Approach: run the real database code, single-threaded, inside a deterministic
discrete-event simulator with injected faults; any failure replays exactly from its seed (§4).

**How it works (§4).** All nondeterminism - network, disk, time, random numbers - sits behind
interfaces; production uses a thin shim to system calls. Code is written in Flow (actors over
C++); multithreading is avoided (one process per core). Workloads with built-in invariant
checks are the oracles; recoverability is checked by restoring the simulated hardware and
waiting for recovery. Faults: machine/rack/datacenter failures, network partitions, latency,
corruption of unsynced writes on reboot. "Buggification": code-level hooks that return
rare-but-legal behaviour (spurious errors, delays, odd tuning values). Swarm testing
(groce-2012-swarm) picks per run the cluster size, workloads, fault parameters, tuning values
and the subset of enabled buggify points. `TEST(cond)` macros count how many runs reached a
condition, to find untested states.

**Results, with their conditions.** Field evidence only (§6.2): CloudKit ran FDB for more
than 0.5 M disk-years without a data-corruption event; replica checks never found an
inconsistency; the team rewrote subsystems it would not have dared to otherwise. No controlled
comparison, no bug counts.

**Limits.** Authors: cannot find performance issues; cannot test third-party code or code not
written in Flow; OS and file-system contracts weaker than believed caused bugs (§4). Mine: the
0.5 M disk-years figure mixes test quality with design and operations; it is not evidence that
simulation found the bugs.

**Takeaways for Everygraph.**
1. *We have the seams already.* `ByteSource`/`ByteSink` and the memory accountant are FDB's
   "abstracted nondeterminism"; `everygraph_io::faults` (`Faulty`, k-th op fails, two
   after-failed-sync behaviours) is a narrow simulator. Level for I/O.
2. *Buggify inside the engine.* Missing: rare-but-legal behaviour inside our code under a test
   cfg - a spill forced at the smallest buffer, `try_reserve` failing at the k-th call, a chunk
   size of 1, a read pool returning short reads, the planner choosing the out-of-core regime
   on tiny graphs. Each hook is a one-line `if buggify!(site)`; a seeded run enables a random
   subset (swarm). Where: `everygraph-core` (macro), sites in io, ingest, kernels' planner.
   Cost: ~50 lines + sites; zero in release builds. Cheapest test: three sites, run the oracle
   CI corpus with random subsets; count new failures.
3. *`TEST(cond)` counters* are cheap and answer Goldstein's adequacy gap (goldstein-2024-pbt):
   count how many oracle runs hit "chunk boundary inside a hub", "spill happened",
   "budget refusal". Add to the oracle report.
4. *Not a model for kernels' threads.* FDB avoids multithreading; our kernels use threads.
   Determinism (ADR 0014) gives equal results, not a replayable schedule; races still need
   Miri/TSan/loom, not simulation.

**Safe claims and do-not-claim.** Safe: "FDB tests its real code in a deterministic simulator
with fault injection, buggification and swarm-chosen configurations". Do not cite the 0.5 M
disk-years as a measured effect of simulation testing.

**Citation leads.** FDB's open swarm framework [7]; Will Wilson's talks on deterministic
simulation (no paper); TigerBeetle's VOPR and Antithesis (industry, no peer-reviewed paper -
verify before citing); Jepsen analyses.

**Decision proposed.** experiment (buggify hooks + TEST counters at 3-5 sites); keep thread
races out of scope of this method.

## zhuang-2023-gamera

```yaml
title: Testing Graph Database Systems via Graph-Aware Metamorphic Relations (Gamera)
authors: Zeyang Zhuang, Penghui Li, Pingchuan Ma, Wei Meng, Shuai Wang
year: 2023
venue: PVLDB 17(4), 836-848
doi: 10.14778/3636218.3636236
record: crossref:10.14778/3636218.3636236
fulltext: https://doi.org/10.14778/3636218.3636236 (VLDB open, CC BY-NC-ND 4.0)
local: /home/tux/graphlab/papers/testing/2023-zhuang-gamera.pdf sha256:53452292c37a18d4bbf620f6f5f3b9c2c6bd163295a4ca308c54dc9d30bdf3d7
read: full
read_parts: [§1-9, Tables 1-6, Listings 1-5]
retrieved: 2026-11-30
area: r7-trust
cites: [hua-2023-gdsmith, kamm-2023-gdbmeter, rigger-2020-tlp, rigger-2020-norec, mckeeman-1998-differential]
cited_by: []
```

**Problem and contract.** Logic bugs (wrong result sets) in graph databases queried by Cypher
or Gremlin, without a reference system. Oracle: metamorphic relations (MRs) over query results
on one database. Graphs are small random labelled property graphs (100 nodes, 200 edges).

**How it works.** Three MR classes (Table 2, §4). *Elementary*: spouse symmetry; ancestor ⇔
descendant; B in out-k-hop(A) ⇔ A in in-k-hop(B); connectivity transitivity; path counts
(paths A→B × paths B→C avoiding A = paths A→C via B); shortest path does not get shorter when
an inner node is removed. *Compound*: pattern fusion (result of p AND q = R_p ∩ R_q; OR = ∪)
and pattern partitioning (TLP on graph patterns). *Dynamic*: add, delete, update data, or
change data irrelevant to the pattern, and predict the change of the result. Queries come from
GDsmith's skeleton generator (Cypher) and Grand's traversal model (Gremlin) (§5).

**Results, with their conditions.** 7 GDBs, 10 rounds per MR class per GDB, 1,000 rounds for
deletion; 48 h in total on a 6-core i7, 32 GB, macOS (§6.1). 39 bugs, 15 confirmed, 3 fixed
(Table 4). By class (Table 5): compound 30 (fusion 25, partitioning 5), dynamic 4, path 3,
node/edge 2; update and irrelevant-data MRs found 0. By type (Table 6): 21 logic, 9 crash,
9 error. Grand: 1,420 reports from 10,000 queries, 8 true bugs, all crash/error, 0 logic.
GDBMeter: 5 logic bugs, all also found by Gamera. GDsmith: true positives not counted (§6.3).
Graph size: "negligible impact" from a preliminary study whose data are not shown (§6.1).

**Limits.** Authors: duplicates and manual reduction; incomplete syntax, no graph algorithms
such as pageRank() (§7). Mine: (1) the class of a bug is assigned by hand ("closely related",
§6.2), and crashes found by a single query are counted under the MR that issued it; so
"30 of 39 by compound MRs" includes crash and error bugs, and Table 5 cannot be read as logic
bugs per relation. (2) The path-count MR is not sound as stated: a simple A→B path joined to a
simple B→C path can repeat a node; §4.1.2 gives no condition against it. "No false positives
since it is MT" (§6.3) is a claim, not a measurement. (3) No statistics, one run per setup,
no time-to-bug. (4) Comparison with GDBMeter is on newer versions that GDBMeter already
cleaned.

**Takeaways for Everygraph.**
1. *Correction to m3-16's "Why".* It says "in Gamera the union and partition relations found
   30 of 39 bugs". Gamera's compound MRs are set algebra over *query results* (fusion 25,
   partition 5), not disjoint union of graphs, and the 30 include crash/error bugs. The support
   for graph union/cut on kernels is GSlicer (mang-2025-graph-cutting), not Gamera. Edit the
   sentence; cost nil.
2. *Fusion for views (ADR 0010, m7-04).* view(p ∧ q) has edge set E_p ∩ E_q and
   view(p ∨ q) has E_p ∪ E_q; degrees and edge counts of the AND/OR views follow by
   inclusion-exclusion; masked and materialized forms must agree. With TLP (rigger-2020-tlp) this
   is the pair that found 30 of Gamera's bugs. Where: `crates/everygraph-query/tests/`. Cost:
   tens of lines. Test: seed a bug in predicate composition (OR evaluated as AND on one block
   boundary) and check the fusion relation catches it.
3. *Elementary MRs for m7 point queries (ADR 0021).* out-k-hop/in-k-hop symmetry reaches the
   derived in-adjacency (m2-11), like R5; "removing an inner node never shortens d(a,b)" and
   d(a,b) = d(b,a) (undirected) for m7-02. Exact, cheap; add when m7-01/02 land.
4. Skip the path-count MR and dynamic/update MRs: unsound or 0 bugs.

**Safe claims and do-not-claim.** Safe: "graph-aware MRs found 39 bugs (21 logic) in 7 graph
databases on 100-node graphs; Grand's differential oracle gave 1,412 false alarms in 10,000
queries". Do not claim: "union/partition relations find most bugs", "larger graphs do not
help" (no data shown), or any per-relation logic-bug rate.

**Citation leads.** GDBMeter (Kamm et al. ISSTA 2023); Grand (Zheng et al. ISSTA 2022,
10.1145/3533767.3534409); artifact github.com/cuhk-seclab/Gamera; GraphGenie
(jiang-2024-graphgenie); later GDB testers citing Gamera (search "graph database testing"
2024-2026).

**Decision proposed.** adopt (fusion + TLP for views; k-hop symmetry for point queries);
reject the path-count MR. Correct m3-16's citation.

## zoghbi-2026-cargo-scan

```yaml
title: Auditing Rust Crates Effectively
authors: Lydia Zoghbi, David Thien, Ranjit Jhala, Deian Stefan, Caleb Stanford
year: 2026
venue: arXiv preprint (v1, 6 Feb 2026)
arxiv: 2602.06466
record: arxiv:2602.06466
fulltext: https://arxiv.org/pdf/2602.06466
local: /home/tux/graphlab/papers/r7-trust/2026-zoghbi-cargo-scan.pdf sha256:c9f58a9968b1176d9a46badf69e95a7a65c68d49ab1fd4b3c06813ec0a8e62d8
read: partial
read_parts: [abstract, §1, §2 (manual auditing does not scale; cargo-vet critique), §3 overview of the effect model (incl. build scripts and procedural macros as effects)]
retrieved: 2026-11-30
area: r7-trust
cites: [ladisa-2023-supply-chain]
cited_by: []
```

**Problem and contract.** Auditing third-party Rust code for supply-chain risk without
reading every line. Cargo Scan finds "effects" (file system, network, process, FFI, unsafe
operations, build-time code such as procedural macros) and tracks them across crate and
module boundaries, so an auditor reads only flagged sites, with call-graph context.

**Results, with their conditions.** Auditing hyper and all its dependencies: a median of
0.2% of lines needed inspection compared with whole-crate review; 69.2% of flagged effects
could be decided locally; about 3.5K of the top 10K crates classified safe automatically;
dangerous effects concentrate in about 3% of the crates that need review (abstract).
cargo-vet records approvals with unstructured comments, so audited crates may still need a
look, and trust-based sharing "does not really simplify the review process" (§ 2).

**Limits.** Preprint; the authors' own tool; one deep case study (hyper).

**Takeaways for Everygraph.** Our 216 third-party packages (50 build scripts, 13
procedural macros; ladisa-2023-supply-chain) are a small audit if only flagged effects are
read. Before the first release: run an effect scan once over the lock file and record what
each crate with build-time code or I/O does; re-run on lock-file changes. Alternatives:
cargo-vet with imported audits (cheap, shallow), or nothing beyond `cargo deny` (today).
Cost: an afternoon per pass, by inference from the 0.2% figure; the tool's maturity is
unknown. Cheapest test: run it on `Cargo.lock` and count flagged sites.

**Safe claims and do-not-claim.** Safe: "an effect-based scan cut the audit of hyper's
dependency tree to a median of 0.2% of lines." Do not claim the scan proves safety.

**Citation leads.** cargo-vet (Mozilla); cargo-crev; Cargo Sherlock (2025, trust costs);
"A Closer Look at the Security Risks in the Rust Ecosystem" (TOSEM 2023).

**Decision proposed.** experiment once before the first release; monitor the tool.
