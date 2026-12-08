# r7-trust: synthesis

Area: numerics and determinism at least cost, testing a graph engine, security of readers
and decoders, and honest measurement. Written 2026-11-30 from the cards in `cards.md`. Every
claim below names its card; a card names its primary source (page, table or file and line).
Nothing was built, run or measured for this synthesis except the reads of our own code
that the cards cite.

## 1. What was studied

114 cards: 45 read in full, 63 partial (the sections named in each card), 1 from code, 2
from the abstract only (marginal), 3 inaccessible (listed in `missing.md`). Five helpers
under the area lead's brief wrote 82 of them (numerics 20, testing 19, readers and crash
consistency 17, benchmark statistics 18, energy and cost metrics 8); the lead wrote 29. The
lead checked a sample of each helper's claims at the source, and every claim used in § 10
against the source or our code; the checks are named where they matter. The frontier is
`queue.md`.

**Round 2 (2026-11-30).** The coordinator's OpenAlex citation graphs (4 × 400 rows) were
triaged into `queue.md`; three new works were read (costa-2026-changepoint,
schloegel-2024-sok-fuzzing, beyer-2019-reliable, all partial). Six cards behind § 10's
takeaways were read again in full (kalibera-2012-effectsize, laaber-2019-microbenchmarking,
vanderkouwe-2018-crimes, wei-2018-singularity, petsios-2017-slowfuzz,
raffin-2024-rapl-software); mcconnell-2011-certifying and krause-2025-detjet were read
further but stay partial, for the reasons in § 10. r3-communities' round 2 (its synthesis
§ 2.5, from full reads of the two partitioning papers) corrected T4; § 2.2 and § 10 now
carry the correction. Every other code fact in § 10 was re-checked on `origin/main`
165e8b75.

**Late papers (2026-11-30, branch `research/late-papers-b`).** The owner downloaded three
closed works; each is now read in full: mang-2025-graph-cutting (was: code),
lecuyer-2017-parallelrng (was: inaccessible), collange-2015-exblas (was: code). GSlicer's
paper corrects one count and adds three points to m3-16 (§ 3.3); the other two confirm
§ 2.1 and change nothing.

Our side, as of `origin/main` 2c861d69. The earlier reviews' challenges were mostly built:
pinned maths, an exact accumulator and a counter-based generator in `everygraph-core`
(`math.rs`, `exact_sum.rs`, `rng.rs`); fixed-point Leiden weights; the determinism grid
(`everygraph-determinism`) with order probes; the no-OOM suite with slope tests, a memory
search and k-th-reservation failures (`everygraph-memtest`); fuzz targets for every format
with corpus replay on pull requests and nightly campaigns; fault-injecting I/O
(`everygraph_io::faults`); cargo-mutants on pull-request diffs; Miri under Tree Borrows and
TSan; rank intervals, ratio intervals and interleaving in the harness. So this review asks
what is still missing, what is weaker than it looks, and what costs more than it needs.

## 2. Numerics and determinism at least cost

### 2.1 The mechanisms we have are the cheapest known, class by class

| Class of sum or choice | Our mechanism | Cheapest known alternative, with its cost | Verdict | Cards |
|---|---|---|---|---|
| Per-node accumulator in a fixed pull order | plain f64 adds in list order | — (free) | level | sota-numerics § 3, xie-2025-fprev |
| Global scalar (2m, Q, dangling mass, residual) | `ExactSum`, 68 × 32-bit digits, 3 digit updates per add | Neal's small superaccumulator (same class; < 2× ordered summation, serial); ReproBLAS binned K = 2–3 (≈ 6–9 FP ops per element, not exact); Neal's large accumulator (≈ 2× faster per add, 40 KiB each) | level per add; **the fixed cost is ours to cut** — one `ExactSum` per reduction block cost 4% on orkut (`pagerank.rs` l. 304–305, PR #339), now one per worker | neal-2015-superaccumulators, ahrens-2020-binned, demmel-2015-reproducible, collange-2015-exblas |
| Schedule-dependent sums (atomics, buckets, aggregation) | fixed-point i64 (`weights.rs`) | reproducible float GROUP BY ≈ 2× (geomean 1.87–2.41), sorting to fix order 7×, integers 1× | **ahead of** float alternatives; the cheapest known | hallberg-2014-integer, muller-2018-aggregation, shun-2014-phaseconcurrent |
| Fixed reduction tree over node ranges | reduction blocks, a function of the graph | ReproRed: fixed tree decoupled from the schedule, median slowdown 0.8% (0–12.7%) on up to 768 cores | level | stelz-2025-bitrepro |
| Random draws | Philox4×32-10 keyed by (seed, purpose, entity, level, round, draw) | SplitMix: fewer operations per bit (estimate), but no key: streams can overlap | keep Philox; per-use keys, never per thread, are what L'Ecuyer et al. recommend (full read) | salmon-2011-philox, steele-2014-splitmix, lecuyer-2017-parallelrng |
| Transcendentals | pure-Rust `libm` at a pinned version; golden vectors on four targets | correct rounding (CORE-MATH): one right answer, also across libraries; scalar cost within 2× of glibc and Intel (brisebarre Table 5); no published CR vector functions (§5.2); glibc's own CORE-MATH integration shipped a `sinh` bug | one pinned implementation suffices for ADR 0014; adopt correctly rounded functions one by one when they land in the pinned crate; measure before using them in vectorized loops (layout, HyperBall) | arteaga-2014-bitrep, gladman-2026-libm, brisebarre-2025-correctrounding (full, late papers f) |

So the per-operation price of determinism is already at the floor the literature knows.
Two cheap improvements remain:
- **ExactSum's fixed cost.** Track the range of digits in use; carry, merge and round only
  that range; make the sign branch-free. Cost: about 50 lines in `exact_sum.rs`; test:
  the existing golden vectors and an interleaved A/B of PageRank on orkut with one
  accumulator per reduction block (the 4% case). Card: neal-2015-superaccumulators.
- **Order probes on a hub in the streamed regime.** The ±M probe exists for `scan` on a
  path graph (`suite.rs` l. 378); a star whose list crosses decode batches and I/O buffers,
  at two budgets, is the case the earlier review named and nothing tests yet. Card:
  xie-2025-fprev.

### 2.2 Where determinism costs real time: synchronous rounds, not sums

The only measured large price is deterministic Leiden: 2.4–3.0× asynchronous at 16 threads
on lj and orkut, and no scaling past 8 threads (lab; ADR 0014; the official re-measurement
of production Leiden is planned for the M4 window, m1-04). The literature says this price
is not inherent:

| Work | Deterministic ÷ non-deterministic | Conditions | Card |
|---|---|---|---|
| Internally deterministic algorithms (BFS, MIS, spanning forest, sort) | 0.96–1.12× | 64 threads, PBBS | blelloch-2012-internal |
| Phase-concurrent hash tables, edge contraction | 1.07–1.26× | 40 cores, integer values | shun-2014-phaseconcurrent |
| Deterministic Galois (generic DIG scheduling) | median 4.2× | the loss is locality: DRAM accesses explain it (R² = 0.72) | nguyen-2014-dig |
| Mt-KaHyPar-SDet, whole partitioner | never above 2× (no geomean given) | 64 threads, 564 instances; local moving is a minority of the time; 16, 3 and 5 sub-rounds in preprocessing, coarsening and refinement | gottesburen-2022-deterministic § 4.6 |
| Deterministic synchronous clustering by local moving (Mt-KaHyPar coarsening), like for like | **1.16× (random sub-rounds), 1.24× (prefix doubling)**, geomean, same final quality | 64 cores; prefix doubling = 100 one-vertex sub-rounds, then doubling to 1% of the vertices: about 200 sub-rounds per pass | krause-2025-detjet § 6, § 7.2 |
| DetJet against Mt-KaHyPar-Default, whole partitioner | 1.15× (geomean) | **not like for like**: Jet refinement against parallel FM, two different algorithms | krause-2025-detjet § 7.5 |

Our design is the Mt-KaHyPar one (frozen state, sub-rounds, ordered or commutative
commits), and our commits are already cheaper (fixed-point i64, no sort). **Correction
(round 2, after r3-communities § 2.5):** the first version of this section read the
literature as "deterministic local moving costs 1.15–2× with 1–16 sub-rounds, ours costs
2.4–3× with 64–128". That premise does not hold. The 1.15× compares two different
refinement algorithms; the ≤ 2× is a whole-partitioner bound. The like-for-like number is
Mt-KaHyPar's synchronous clustering: 1.16–1.24× its asynchronous version at 64 cores, with
about 200 sub-rounds per pass — more than our 64–128
(`(n_level / 65,536).next_power_of_two().clamp(4, 1024)`, `community/src/level.rs` l. 584).
Krause et al. put the cost on the approval step and more frequent synchronization, not on
the number of sub-rounds, and our lab measured that fewer sub-rounds (4–16) raise our work
1.4–2.3× (r3, from `9f0476a5d069:lab/m1-04-det-leiden-scaling`). DIG's locality argument
(nguyen-2014-dig) does not explain the gap either: Mt-KaHyPar's random split scatters
memory access as much as ours. What remains: a synchronous local-moving step can cost
about 1.2×, so our 2.4–3.0× is not a law of determinism, and the candidates are the fixed
costs of each sub-round (scatter, barrier, commit) and avoidable conflicts (swap
prevention, krause-2025-detjet § 6). **The decision this changes:** ADR 0014's trigger
"deterministic Leiden above 2× async at 16 threads" is judged only after r3's E1, which
must report a phase profile per sub-round and include swap prevention as an arm. Do not
cite "64–128 against 1–16 sub-rounds" as the cause.

### 2.3 Three classes of kernel, three costs

From blelloch-2012-internal (internal vs external determinism), bocchino-2009-default and
shun-2014-phaseconcurrent, applied to our catalog:
- **Unique-answer kernels** (BFS levels, WCC partition labelled by its smallest id, core
  numbers, triangle counts, degrees): any order gives the same answer; determinism costs
  only a canonical output form. Our labelling by smallest id is that form.
- **Choice-bearing kernels** (BFS parents, spanning forests, MIS, colouring, matching):
  several answers are correct; a priority rule (write-min, deterministic reservations,
  seeded priorities) fixes one at ≈ 1–1.12× cost. BFS parents in `everygraph run` must
  name their rule in the semantics spec.
- **Order-sensitive kernels** (float PageRank, eigenvector, Leiden, LPA, layout): the
  answer depends on the order of floating-point or greedy steps; they need fixed trees,
  exact or fixed-point sums, and synchronous rounds with seeded ties. Only here does
  determinism cost more than a few per cent.

Use these terms in ADR 0014 and in each kernel's capability sheet (QUESTIONS.md asks for a
determinism field per algorithm): the planner may then pick any physical strategy for a
unique-answer kernel without a determinism review.

### 2.4 Determinism changes answers, not only bits

stelz-2025-bitrepro gives outside evidence for ADR 0014's default: in maximum-likelihood
phylogenetics, the core count alone made 31% of 10,130 tree searches diverge, and 8% of the
diverging ones ended significantly worse. Greedy searches driven by float sums — Leiden and
LPA among them — are of that kind. shanmugavelu-2024-nonassociativity shows the same in deep
learning: PyTorch's scatter/index_add (the GNN aggregation) gave 1,000 different weight
sets in 1,000 runs. A critical preprint (vokhmintsev-2026-bitwise, weak source) argues that
hash tests on short runs are inductive; our structural rules R4–R6 answer that, and both
should stay.

## 3. Testing a graph engine

### 3.1 Our invariants are not certificates (checked in the code)

The oracle's invariant checks (`crates/everygraph-oracle/src/invariants.rs`) are the only
correctness check where no reference runs: graphs above the Python references (tier 2 and
larger, the LDBC profile aside), the memtest and regime runs. Against the certificate
conditions of mcconnell-2011-certifying, three accept wrong outputs:
- **SSSP** (`sssp`, l. 515–544) checks the three conditions of a shortest-path tree that
  are sufficient only for **positive** weights. Our semantics allow zero weights
  (`docs/spec/graph-semantics.md` l. 341). An output that under-reports distances on a
  zero-weight cycle passes (the paper's Fig. 4); with the tolerance, so can a cycle of
  tiny weights. Zero-weight cycles are also where GraphFuzz found a real bug
  (yan-2025-graphfuzz).
- **WCC** (l. 97–106) accepts an **over-merged** partition (two components under one
  label pass "smallest id" and "constant along edges").
- **Core numbers** (`cores`, l. 546–565) prove only a lower bound: an all-zero output
  passes.
Fix: witnesses (parent pointers with hop counts for SSSP; a parent or rank per node for
WCC; a peeling order for core numbers) or a cheap independent recount in the checker.
About 100 lines. The cheapest test feeds each checker the three wrong outputs; today they
pass (inference from the code, not run).

### 3.2 A planner oracle that needs no timing: monotone estimates

CERT (ba-2024-cert) tests a query optimizer through its estimates only: a more restrictive
query must not get a larger estimated cardinality. It found 13 issues in three DBMSs, 11
confirmed or fixed, none called a false alarm, at 386× AMOEBA's throughput, and is immune
to timing noise. Our planner exposes the same kind of estimates without running
(`planner/mod.rs`: `Estimate`, per-phase seconds, peak, regime, refusals). Relations that
must hold: more budget never raises estimated time or bytes read and never turns "fits" into
a refusal; a view never needs more than its parent; more threads raise the peak only by the
per-thread terms. A sweep of budgets in 256 MiB steps on generated graph shapes flags every
jump above, say, 1.5× between neighbouring budgets: each is either a named regime switch or
a bug. This is the testing side of the owner's "no cliff at 63 vs 64 GiB" (QUESTIONS.md).
Estimate-level only: cliffs of the real machine need the measured sweep (§ 7, E4).

### 3.3 Metamorphic relations (m3-16): what to build, in what order

**Order and size.** Build first R2/R3 (graph cutting, exact where possible), R11
(zero-weight edges and path decomposition; chen-2018-metamorphic records a real fault found
by adding a zero-weight edge, yan-2025-graphfuzz another), R5 (reverse arcs: reaches the
derived in-adjacency) and R7 (scale weights by 2^k: bit-exact). Then R4 and R6; R1 and R12
last. Stop near 6–10 relations and measure each one's kills on the seeded bugs and on
cargo-mutants mutants; rank relations by how much the follow-up run's coverage differs from
the source run's (ba-2026-coverage: as fuzzing feedback, 6.2 vs 4.4 bugs per 24 h), and run
the follow-up under a different configuration from the source (segura-2016-survey: good
relations come from the semantics and make the follow-up run differ; 5–9 relations is
typical).

**A correction to the plan's evidence.** m3-16 and `sota-testing.md` read Gamera's "compound
relations found 30 of 39 bugs" as support for graph union and partition. In Gamera the 30
come from fusing (25) or partitioning (5) the graph-matching *patterns of queries*; the
data graph is never split (§ 5, checked at the source); 21 of the 39 are logic bugs
(zhuang-2023-gamera, Table 6). Graph cutting's support comes from
GSlicer alone (mang-2025-graph-cutting, read in full in the late-papers round). Gamera's fusion plus TLP fit our views (m7-04);
its path-count relation is unsound as stated; do not adopt it.

**Generation.** Tally the input distribution of every property test (QuickCheck's
`classify`/`collect`): our strategies keep self-loops in only about 15% of cases and report
no distribution (claessen-2000-quickcheck). Per-test swarm masks (omit a random subset of
features: loops, isolates, reciprocal arcs, weights) gave +42% distinct compiler crashes,
while a small fixed set of configurations hurt (groce-2012-swarm, Table 7). Targeted PBT
only where a monotone utility exists — memory and depth counters in m3-10
(loscher-2017-targeted: a rare graph in 17,666 tests against none in 10^5). Report
adequacy for property tests, the gap practitioners name (goldstein-2024-pbt).

**What mutation and fuzzing results can claim.** A mutation score shows that tests react to
small syntactic changes in covered code; 73% of real faults couple to a mutant, but 17%
cannot — algorithm changes, overflow, NaN — which are our costly kernel bugs
(just-2014-mutants). Our in-diff, advisory setup with capacity mutants kept is level with
Google's practice (petrovic-2022-mutation); add a log of the "arid" rules. A 2026
replication finds that when tests are written from code that may be wrong (LLM-written
tests in their study), coverage stops tracking bug detection and mutation analysis does not
apply (zhao-2026-replication). Our tests are agent-written: expected values must come from
the semantics, references or relations, never from running our own code. Fuzzing can
claim "no crash on these inputs in this time" and nothing more; comparisons of fuzzers
need repeated trials and ground-truth canaries (klees-2018-fuzzing). Read every structured
target's decisions from one `arbitrary` stream and report the share of valid inputs each
night (dutra-2023-formatfuzzer). For simulation testing, add buggify hooks and `TEST()`
counters at 3–5 I/O sites; FoundationDB's 0.5 M disk-years is not evidence that the method
works (zhou-2021-foundationdb). Differential testing needs an explicit filter of
implementation-defined differences and an automatic reducer (mckeeman-1998-differential);
our oracle has no reducer beyond proptest's shrinking. Forced-plan differential testing
(ba-2024-dqp) is what our cross-configuration identity already does: add a test-only
switch for every planner decision.

Evidence that shapes m3-16, from cards read here:
- Graph cutting found 39 bugs in NetworkX, Kùzu and Neo4j, 34 confirmed, of which **11
  logic bugs** and 22 crashes (paper Tables 2–3; **corrected** from "14 logic", an earlier
  count of the artifact's CSV that included unconfirmed and duplicate rows). Graphs of at
  most 200 nodes, tolerance 1e-2 (artifact). Two reports were dropped by the developers as
  "floating-point issues". Ours can compare **exactly** wherever the semantics allow —
  integers, dyadic weights, `ExactSum` totals — which is stronger.
- Three additions to m3-16 from the full read (mang-2025-graph-cutting, takeaways 3–5):
  (a) the paper checks PageRank only by pairwise order; m3-16's value relation
  `(n1/n)·PR_1(v)` is stronger but holds only without dangling nodes, so the generator
  must enforce that and fall back to the order relation; (b) its best bug class is data
  interference (results changed by unrelated data): draw G2 from a different generator
  (other edge types, loops, weights) than G1; (c) relations mined by running the code were
  wrong in 2 of 10 checked cases (τ = 20): a mined relation is a proposal, not a test.
- Coverage did not predict GSlicer's Kùzu bugs: all were in lines the unit tests already
  covered (paper § 5.3). Measure m3-16 by kills on seeded bugs, not by coverage.
- TLP partitions on a predicate (rigger-2020-tlp: 175 bugs, 77 logic). Our views have an
  exact analogue: view(p) and view(¬p) partition the edges; additive results add.
- NoREC compares the optimized system with itself made unable to optimize
  (rigger-2020-norec). Our determinism grid already compares regimes, sources and view
  forms; the gap is a forced naive twin for every work-avoidance path (pruning, frontier
  switching) that r1-ooc may add.
- Output features as corpus feedback beat coverage for graph algorithms (coverage
  saturates with fewer than 10 graphs; yan-2025-graphfuzz): grow a nightly corpus of graphs
  whose output signature is new.
- Pattern relations in graph databases found bugs without false alarms where cross-system
  differential testing had more than 80% (jiang-2024-graphgenie): for m7's queries, prefer
  self-relations (k+1 hops ⊇ k hops; dropping a filter gives a superset).
- Structure: one relation interface generic over the existing kernel plug-in, relations
  written once and opted into per kernel, one shared reducer — SQLancer's shape
  (sqlancer-2026: `TestOracle`, generic oracles of 133–227 lines, per-system providers).
- Generation: one byte-driven graph generator for proptest, fuzzing and memtest gives
  Hypothesis-style reduction that keeps graphs valid (maciver-2020-hypothesis).

## 4. Security of readers and decoders, unsafe code, supply chain, crash consistency

### 4.1 Rules for every reader, each with the test that proves it

The SECURITY.md promise — a crafted file cannot exhaust memory past the budget, hang, or
escape — needs five rules (fifield-2019-zipbomb, wen-2020-memlock, wei-2018-singularity,
petsios-2017-slowfuzz, dietz-2012-overflow, bratus-2017-parser, sassaman-2013-langsec):

| Rule | Status (checked by helper C against the code) | Test that proves it |
|---|---|---|
| No pointer overlap; memory held stays linear in bytes read | spec rule written; no test | counting allocator on every fuzz input: held ≤ c × input size |
| No allocation from a declared size before its bytes are read | `-malloc_limit_mb=64` and the zstd-window test exist; a `Vec` grown from a declared count is caught only by the 2 GB RSS limit | the ratio test above |
| Bound work, not only memory | **no hang bound**: `tools/fuzz.sh` sets no `-timeout`, so libFuzzer's 1,200 s default is the only check (checked); the zstd path turns 4 compressed bytes into 100,000 in our own test | a deterministic work counter per decoder (bytes produced, records decoded) with a cap relative to input size, plus `-timeout=10` |
| Checked arithmetic on every value read from input | release builds wrap silently: `[profile.release]` has no `overflow-checks` (checked, `Cargo.toml` l. 101–106), while fuzz builds have them on — the fuzzer sees a panic where users get a wrapped size | replay the fuzz corpus in a release build and compare outcomes with the fuzz build |
| Every length checked against its enclosing length; two readers agree | partly (`verify --deep`, Python readers in `tools/`) | differential fuzzing of the Rust and Python readers of `.eg` and `.egmap` |

**Parquet (m2-06).** RustSec lists 3 advisories for `arrow` (2021) and 1 for `parquet`
(encryption only). But arrow-rs has no fuzz targets (issues #5332, #9742 open), OSS-Fuzz
covers Arrow C++ only, and its 2026 issues include allocations from Thrift-declared sizes,
varint and RLE overflow, an infinite loop in `skip_records` (#12495, open) and arrow-ipc
zero-filling a declared 44 TB body (#10921, open); arrow-rs's SECURITY.md classes panics and
infinite loops as bugs, not vulnerabilities (re-read by the lead at arrow-rs 76d0ac0b), so
advisory counts undercount this class (zheng-2023-rust: resource-management
vulnerabilities, the DoS class, are 11.1% of 360 categorized Rust advisories, and 86.67% of
the tainted-input and resource-management ones are in safe code). **So our wrapper must bound by itself:** footer length ≤ file
length and ≤ a cap; every chunk range inside the file; page sizes and row counts checked
against the budget before decoding; a work bound; `catch_unwind` turned into an
input error; its own fuzz target. This should be in m2-06's acceptance before it ships.

### 4.2 Unsafe Rust and its tools

Our unsafe code is small and concentrated: the SIMD decoder
(`format/src/adjacency/simd.rs`), mmap pages (`io/src/pages.rs`), the five
`unsafe impl Source` of the edge map, and the counting allocator (test tool). The policy is
strict (`undocumented_unsafe_blocks` and `multiple_unsafe_ops_per_block` denied; Miri under
Tree Borrows; TSan). Against the literature:
- The bug classes that apply to code like ours are boundary checks and arithmetic overflow
  in decoders, and **panic safety** (a panic between `set_len` and initialization)
  (xu-2021-rust-cves Table 1: boundary check 12, cleanup-path drop 13, overflow 5 of 186).
  RUDRA's three patterns (bae-2021-rudra) were found by static analysis, not by 24-hour
  sanitizer fuzzing or Miri (none of 8 and 9 bugs in the packages compared). Our
  `unsafe trait Source` is RUDRA's remedy for the higher-order-invariant pattern: level.
- Miri finds UB only on executed paths and runs about 3,000–7,000× slower than native
  (jung-2026-miri). CI runs it on the scalar and SSSE3 decoder paths; **the NEON and wasm
  `simd128` paths never run under Miri** (`ci.yml`, sanitizers job).
- Actions: enable `clippy::non_send_fields_in_send_ty`; add "what if a panic unwinds here?"
  to the unsafe review checklist; replay the decoder fuzz corpora under Miri nightly;
  cover NEON either by Miri on the aarch64 target or by a decoder-equivalence test on an
  arm64 runner.

### 4.3 Fuzzing budget

OSS-Fuzz detected regressions in a median of 5 days with Google's compute; timeouts and
OOMs are its flakiest findings (30% and 20% flaky) (ding-2021-ossfuzz). Our 5-minute PR
campaigns and 1-hour nightly runs are far smaller: the corpus replay on every PR is the
real regression gate; a campaign result is never evidence of absence (Klees et al.). Any
comparison of fuzzing set-ups (E7) needs at least 10 trials per arm and a rank test with an
effect size: with three trials a Mann–Whitney test cannot reject even fully separated
samples, and 63% of 150 recent fuzzing papers ran no test at all
(schloegel-2024-sok-fuzzing). Use a
deterministic work counter, not wall time, as the hang oracle in fuzz targets. After 0.1,
apply to OSS-Fuzz (owner's account needed).

### 4.4 Supply chain

`Cargo.lock` with `--locked`, SHA-pinned actions and `cargo deny` (licences, bans,
RustSec) cover the safeguards experts rate cheapest and most useful, version pinning and
vulnerability scanning (ladisa-2023-supply-chain) — level. Gaps:
- no check for unused dependencies (rated among the best utility-to-cost safeguards);
- branch protection and required review on `main` are owner settings;
- build-time code: 216 third-party packages, 50 with build scripts, 13 procedural macros
  (`cargo metadata --offline`, all features). Malicious packages mostly act at install time
  and stay available for months (ohm-2020-backstabber: 56%, mean 209 days, npm/PyPI/
  RubyGems); an effect scan cut hyper's audit to a median of 0.2% of lines
  (zoghbi-2026-cargo-scan); RustSec advisories took over two years to be disclosed
  (zheng-2023-rust), so `cargo deny` is a floor;
- reproducible builds have high utility and high cost (ladisa-2023-supply-chain); a
  double-build check for binaries and wheels is cheap at the first binary release
  (lamb-2022-reproducible).

### 4.5 Crash consistency and fault injection

Most of the earlier review's challenge 1 is built (helper C, against `tests/container.rs`,
`everygraph_io::faults` and `persist`): the reported fallback and the consent to update after
it (CORDS), all 128 header cuts, garbage in unsynced writes, `persist`, the failed-sync rule
and `sync_all`, the container fuzz target. Still untested:
- **lost synced writes** — 13 of 15 SSDs lost acknowledged writes under power faults
  (zheng-2013-ssd); with a lying flush the honest promise is "never a silent mix", not
  "never a mix";
- **the directory and multi-file case** — `persist` has no model test; resume manifests
  (m2-13) are not built, so this is the cheap time to write an ALICE-style multi-file model
  (pillai-2014-alice) with short exhaustive workloads (mohan-2018-crashmonkey);
- **continuing after a failed sync** — `Faulty::sync` treats data as durable after any later
  successful sync, but Linux marks the failed pages clean and never writes them
  (rebello-2020-fsync);
- **all pairs of pending writes** — 10 of 11 mid-call bugs needed one replayed write
  (leblanc-2023-chipmunk); add all pairs to `crash_images` and widen the double-crash test;
- `persist`'s "content is durable first" is a doc comment; a token type could enforce it
  (bornholt-2016-ferrite). Error-dropping in our code: only CLI stdout reports
  (`cli/src/ingest.rs` l. 215, 318; gunawi-2008-eio).

## 5. Honest measurement

### 5.1 The regression gate as built is not sound (checked in the code)

`compare --write-deltas` sets each case's δ to the widest deviation of **one** A/A
interval (`bench/src/harness/compare.rs` l. 219–222: `need = max(1 − low, high − 1)`), and a
later comparison passes only if its whole interval lies inside 1 ± δ (l. 219). By
exchangeability, the next A/A run exceeds a single A/A run's extent in about half of the
cases: on the 68-case `headline` suite, about 34 cases would alarm with no code change
(arithmetic; kalibera-2012-effectsize, laaber-2019-microbenchmarking,
vanderkouwe-2018-crimes C3 and E3: the same data calibrates and validates δ). Two further
flaws: "interval inside 1 ± δ" is an equivalence test, which also fails when the interval is
merely wide; and the across-run bootstrap ignores the run level, so false alarms grow with
more repetitions ("nearly 60% for 100 executions", kalibera-2012-effectsize § 8.3.2).
**Fix (m3-12):** gate only on interleaved A/B rounds inside one harness run (baseline and
candidate binaries), with ratios paired by round (bulej-2020-duet); three verdicts —
regression (interval low end above 1 + δ), within, inconclusive (add rounds); δ of 1–2%
from the practical effect, not fitted to noise; validate the rule on held-out A/A runs and
seeded slowdowns (laaber-2019-microbenchmarking: ≤ 5% false positives over 100 draws);
Holm correction or a small tracked subset, since a 2.5% one-sided test per case gives
1 − 0.975^68 ≈ 82% chance of at least one alarm per suite at δ = 0 (arithmetic). For the
weekly series, change-point detection plus canary cases (daly-2020-changepoint: fixed
per-test thresholds gave about 100 alerts per useful one at MongoDB), but only once a
series has about 50 points: the first broad test of CPD on performance series excluded
shorter series, notes that methods fail below 30 points, and found binary segmentation at
default parameters best (94% precision, 83% recall against expert labels), as a review
list, not an alarm (costa-2026-changepoint, preprint). At one point a week that is about a
year; until then the paired in-run gate is the only gate.

Read depth (round 2): kalibera-2012-effectsize and laaber-2019-microbenchmarking are now
read in full and confirm the section. Kalibera's "nearly 60%" is the case where a varying
level is left out of the model (the build there, the run for us), which is the mechanism
claimed here. vanderkouwe-2018-crimes (full) supports the fix by analogy only: C3 and E3
are defined for security-defense evaluations. The ≈ 50% per-case figure is our arithmetic
from exchangeability, not a measured number; E5 measures it.

### 5.2 What the harness still lacks, by source

| Gap | Source | Cost | Issue |
|---|---|---|---|
| Run-level variance in across-run compares; ratios paired by round | kalibera-2013-rigorous, kalibera-2012-effectsize, bulej-2020-duet | stats code, ~100 lines | m3-12, m3-18 follow-up |
| Order-sensitivity check (fixed vs random order, Kruskal–Wallis) | duplyakin-2023-ordering | one window | m3-26 (already lists "interleaving checked against run order") |
| Layout randomization (environment padding per repetition) for claims under 5% | mytkowicz-2009-wrongdata, curtsinger-2013-stabilizer | ~10 lines | m3-33 or m3-26 |
| Steady-state check once per case | barrett-2017-warmup, traini-2023-steadystate (43.5% of 586 JMH benchmarks inconsistent) | report code | m3-33 |
| Fingerprint: EPP, scaling driver, temperatures, effective frequency, THP fallbacks, drive firmware, SMT state and boost setting | barrett-2017-warmup, maricq-2018-variability, sota-measurement challenge 5, beyer-2019-reliable (hyper-thread sharing +53% CPU time, boost +39% vs +22% contention, § 4.3–4.5) | small | m1-21, m3-26 |
| Adaptive stopping to an interval width; `repetitions_for` checked empirically (normal theory gives 7/151/396 runs at CoV 1/5/8.1% where CONFIRM gives 12/121/670) | hoefler-2015-benchmarking, maricq-2018-variability | small | m3-18 follow-up |
| Never decide on the minimum | chen-2016-robust (its model assumes controlled frequency) | none | — |
| Fairness: run the `-march=native` reference builds; a held-out graph for defaults tuned on reported graphs; preprocessing time for every tool | raasveldt-2018-fair | spec changes | m3-26, m8-03 |

Corrections to the earlier review, found at the primary sources (D1's re-check): Barrett:
"all but identical" at 15 processes, not 10; Duplyakin: 64–66% of artefacts use a fixed
order (94–96% fixed *or undefined*); Laaber § 6.1.3 does not propose a per-case δ from one
A/A run (that design is ours); Bulej's RQ3 compared idle and loaded hosts of a private
cloud, not bare metal; Stabilizer's 6.7% is a median; Maricq's 710/713 non-normal is for
data pooled across servers (about half passed on a single server).
`docs/research/sota-measurement.md` should be corrected where it is cited.

### 5.3 Graph-benchmark protocol (m8-03)

Rules 1–3, 5, 6 and 9 match their primary sources (mehrotra-2024-sok § 4,
iosup-2016-graphalytics § 2, mcsherry-2015-cost). Amendments:
- PageRank: make **time to convergence** the headline (the SoK's recommendation), keep
  fixed iterations beside it, and add edges traversed (our work counters).
- Triangles on directed graphs: state the triangle type (SoK recommends trust triangles).
- Datasets: hashes *and* DOIs; state preprocessing and its time for every tool.
- A failure is a result: Graphalytics' SLA counts OOM and timeout as "did not complete".
  Aggregate with **performance profiles** (dolan-2002-profiles), which count a failure as
  r_M instead of dropping the case, beside per-case ratios with intervals; state the tool
  set, since profiles move when a tool is added (Gould–Scott, missing).
- Add the **stress-test dual** of the capacity curve (smallest graph that breaks, per tool)
  and a **budget form of COST** (smallest memory budget at which our run beats the
  one-thread in-RAM COST code).
- Use Papadopoulos et al.'s eight principles as the outline of the methods page
  (papadopoulos-2019-principles).
- Two GAP run rules to add (beamer-2015-gap): only the graph is reused between trials
  (buffers are allocated inside the timed region), and any adaptive choice (relabelling,
  direction switching, conversion) is timed. GAP verifies every output (property checks,
  a second serial algorithm, PageRank by one more iteration's L1 change below 1e-4).
- For the cloud instance of m8-03: a baseline micro-benchmark per session, fresh VMs or
  rests between runs, instance, region and date recorded; cloud token buckets make runs
  depend on earlier runs, and some workloads needed 70 or more repetitions for a 95%
  interval within 1% (uta-2020-reproducible).

### 5.4 Energy and resource-time (m9-17)

RAPL on this host is root-only since PLATYPUS (lipp-2021-platypus; checked:
`energy_uj` permission denied, `perf_event_paranoid = 2`). AMD Zen 1–4 expose only package
and core domains, no DRAM (raffin-2024-rapl-software). On Zen 2 the values are modelled and
miss memory energy: a 7.6% (21 W) wall-power difference showed in RAPL as 0.08%
(schone-2021-zen2 § VII). On Zen 3, RAPL "significantly overestimates" against socket
sensors but tracks trends (hernandez-2025-frontier), and is repeatable to about 0.6% at
sampling intervals of 10 ms or more (dauner-2026-sampling, Ryzen 9 5950X). No accuracy study
of Zen 4 against a calibrated reference was found. MLPerf Power requires a calibrated wall
meter for single systems and reports energy only beside the quality reached
(tschand-2025-mlperf-power).

**So:** RAPL can support an exploratory same-machine ratio, labelled "RAPL package,
modelled, Zen 4", only between variants with similar memory traffic: its bias depends on the
workload, so a variant that trades compute for DRAM traffic looks better on RAPL than at the
wall. It needs the owner's action for read access (a udev rule or a small root helper). Any
published energy claim needs a wall meter (the owner's hands). The cheapest falsifiable
test: a logging smart plug, comparing the RAPL ratio with the wall ratio minus idle for one
compute-bound and one memory-bound kernel.

**Resource-time.** Record per repetition: wall time, CPU-seconds from the cgroup, peak
memory, "used GiB·s" (the integral of sampled cgroup memory) and "reserved GiB·s" (budget ×
wall). No graph or analytics paper defines GiB·s by name; serverless billing uses GB-s and
cloud studies price whole instances (leis-2021-costoptimal: the wrong instance can cost
more than 4× the optimum). Dollars are a derived column from a dated price table; cold
(first load or map build included) and warm cost are reported apart
(tan-2019-clouddbms); a break-even plot of cost per run against kernel runs per map build
follows perron-2020-starling. The Pareto view of m9-17: time, used GiB·s and quality;
energy is an optional, labelled column, never the headline and never across machines.

## 6. Every open issue of the area, with its literature and the change proposed

| Issue | State | Literature behind it (cards) | Proposed change |
|---|---|---|---|
| #54 m3-11 determinism CI | open (grid, probes, golden vectors done) | xie-2025-fprev, salmon-2011-philox, arteaga-2014-bitrep, hallberg-2014-integer, stelz-2025-bitrepro | add the hub order probe in the streamed regime at two budgets; keep R15e (full-hash native ↔ wasm32 and x86-64 ↔ aarch64) and R12 (FTZ/DAZ probe in Python); name kernel classes (§ 2.3) |
| #192 m3-16 metamorphic oracle | open, not built | mang-2025-graph-cutting, rigger-2020-tlp, rigger-2020-norec, yan-2025-graphfuzz, sqlancer-2026, maciver-2020-hypothesis, zhuang-2023-gamera, segura-2016-survey, chen-2018-metamorphic, ba-2026-coverage, ba-2024-dqp | build exact relations first (§ 3.3); add the three certificate fixes (§ 3.1) and the PageRank, data-interference and mined-relation points of § 3.3 to its scope |
| #53 m3-10 no-OOM | open (search, slopes, k-th failure done) | wen-2020-memlock, wei-2018-singularity, lemieux-2018-perffuzz, loscher-2017-targeted, ba-2024-cert | add the planner monotonicity oracle (§ 3.2); keep byte-count fitness (ding-2021-ossfuzz: timeouts/OOMs are the flakiest fuzz findings) |
| #191 m2-30 fuzz CI | open (codec canaries, nightly corpus by hand) | ding-2021-ossfuzz, jung-2026-miri, klees-2018-fuzzing, wei-2018-singularity, dietz-2012-overflow, dutra-2023-formatfuzzer | `-timeout` and a work-counter hang oracle; release-build corpus replay; corpora under Miri nightly; share of valid inputs per night; OSS-Fuzz after 0.1 |
| #190 m2-29 fault injection | open (spills, manifests, `persist`, sudo tmpfs left) | pillai-2014-alice, rebello-2020-fsync, zheng-2013-ssd, leblanc-2023-chipmunk, mohan-2018-crashmonkey, bornholt-2016-ferrite, gunawi-2008-eio | add lost-synced-write fates, all pairs of pending writes, continuing after a failed sync, and an ALICE-style multi-file model for `persist` and the manifests (§ 4.5) |
| #41 m2-14 verify | open | ganesan-2017-cords, zheng-2013-ssd | damage in a section of the newest commit is reported as damage, never as "older data"; bit flips beyond one per kind |
| #55 m3-12 perf tracking | open | kalibera-2012-effectsize, kalibera-2013-rigorous, laaber-2019-microbenchmarking, bulej-2020-duet, daly-2020-changepoint, vanderkouwe-2018-crimes | replace the δ-from-one-A/A gate (§ 5.1); paired rounds; three verdicts; change-point detection for the weekly series |
| #265 m3-26 benchmark validity | open | duplyakin-2023-ordering, raasveldt-2018-fair, mehrotra-2024-sok | order-sensitivity test; run the `-march=native` builds; preprocessing time for every tool; a held-out graph |
| #286 m3-33 iteration level | open | kalibera-2013-rigorous, georges-2007-rigorous, barrett-2017-warmup, traini-2023-steadystate | keep; add a one-time steady-state check per case |
| #142 m3-14 warm-up/timeout | open | barrett-2017-warmup | keep |
| #230 m3-21 flaky heap test | open | ding-2021-ossfuzz (flakiness of resource findings) | keep; prefer requested-byte counts to RSS in tests (already the memtest rule) |
| #332 m3-34 test compile weight | open | — (engineering) | out of literature scope |
| #334 m3-36 OOM retries | open | — | keep |
| #100 m8-03 public benchmarks | open | beamer-2015-gap, uta-2020-reproducible, mehrotra-2024-sok, iosup-2016-graphalytics, mcsherry-2015-cost, dolan-2002-profiles, papadopoulos-2019-principles, raasveldt-2018-fair, tschand-2025-mlperf-power | amend rules 1 and 4 (§ 5.3); performance profiles; stress-test dual; budget COST; methods page on Papadopoulos' eight principles |
| #209 m8-11 Graphalytics eligibility | open | iosup-2016-graphalytics, meng-2025-revisiting | keep; validation rules of spec v1.0.5, SLA failures reported |
| #313 m9-17 resource efficiency | open | lipp-2021-platypus, raffin-2024-rapl-software, schone-2021-zen2, tschand-2025-mlperf-power, dauner-2026-sampling, hernandez-2025-frontier, leis-2021-costoptimal, tan-2019-clouddbms, perron-2020-starling | CPU-seconds and GiB·s first; energy only with owner access, labelled modelled |
| #61 m4-05 quality gates | open | (r3) + kalibera-2012-effectsize for intervals | quality numbers with seed-spread intervals; never gate on a single run |
| #186 m1-21 drive state | open | sota-measurement, maricq-2018-variability | add firmware, EPP, temperatures to the fingerprint |
| #166 m2-18 portability lint | open | sota-numerics R2–R3, R8–R9 | keep |
| (new) supply chain before the first release | — | ladisa-2023-supply-chain, ohm-2020-backstabber, lamb-2022-reproducible, zoghbi-2026-cargo-scan, zheng-2023-rust | unused-dependency check; owner: branch protection; one effect scan of the lock file; double-build check at the first binary release |
| (new) unsafe review | — | xu-2021-rust-cves, bae-2021-rudra, jung-2026-miri | panic-safety checklist line; `non_send_fields_in_send_ty`; NEON/simd128 path under Miri or equivalence-tested on arm64 |
| (new) ExactSum fixed cost | — | neal-2015-superaccumulators | track the used digit range; A/B on orkut |

## 7. Experiments proposed, cheapest first

None was run. Costs are estimates; "machine" means this host, coordinated as CLAUDE.md § 7
and PROTOCOL.md require.

| # | Experiment | What it settles | Cost |
|---|---|---|---|
| E5 | Re-evaluate the current gate offline on the existing A/A result files (`bench/results/headline/20261125T101402Z-…`, `…104322Z-…`, the only two runs of one commit): split each run's repetitions in halves to get four pseudo-runs, calibrate δ on one pair, test on the other, count alarms; then the paired-round rule on the same data. A third A/A run of the same commit makes it a clean test | whether § 5.1's ≈ 50% per-case alarm rate holds on our data | minutes, no machine load (a third A/A run: one headline window) |
| E3 | Feed the SSSP, WCC and core-number checkers the three wrong outputs of § 3.1 | whether the invariants accept wrong answers (expected: yes) | seconds, test code |
| E4a | Planner estimate sweep: every kernel × generated shapes × budgets 1–64 GiB in 256 MiB steps × 1/8/16 threads, estimates only; list every jump > 1.5× between neighbouring budgets | estimate-level cliffs (§ 3.2) | seconds to minutes, no execution |
| E6 | Order probe on a star whose list crosses decode batches and I/O buffers, streamed regime, two budgets | R4 for per-node accumulators out of core | seconds, test code |
| E8 | `cargo machete` (or `udeps`) and one effect scan of `Cargo.lock` | unused dependencies; what the 63 build-time crates do | minutes |
| E9 | Decoder tests under `cargo miri --target aarch64-unknown-linux-gnu`, or a NEON-vs-scalar equivalence test on an arm64 runner | whether the NEON path is UB-free and equal to scalar | minutes to an hour of CI |
| E10 | Fuzz corpus replayed in a release build (no overflow checks) against the fuzz build | silent wrap-around in decoders | minutes |
| E2 | PageRank on orkut, interleaved A/B: one `ExactSum` per reduction block, per worker, and the used-digit-range variant | whether the fixed cost (4% case) disappears | about 15 min of machine, exploratory |
| E7 | Output-signature corpus vs the fixed corpus on the `toy.rs` seeded bugs, ≥ 10 trials each, equal wall time, rank test with an effect size (Â12); corpus building charged to its arm | whether GraphFuzz's feedback pays for us | about 1 h CPU, one core |
| E1 | r3-communities' E1 (its synthesis § 8): a phase profile of each deterministic sub-round (decide, barrier wait, commit) against fast Leiden, swap prevention as an arm, E-entry blocks; `perf stat` LLC and DRAM misses as a side measure; the sub-round count sweep only as a secondary arm (fewer sub-rounds already cost more work in lab m1-04) | where the 2.4–3.0× goes, and whether it falls toward the ≈ 1.2× of like-for-like synchronous clustering (§ 2.2) | about 1 h of 16 threads; **needs the coordinator's approval**; r3 runs it |
| E4b | Measured budget sweep for PageRank and WCC on Friendster around every jump E4a flags (8 budgets each), cold cache, residence proven | real cliffs, beyond the estimates | ≈ 1 h in an official window; **needs approval** |

## 8. The owner's two cross-cutting concerns

**Use of the budget the user gives.** This area touches it in testing and measurement, not
in mechanism (r1 and r11 own the mechanism):
- the planner monotonicity oracle (§ 3.2, E4a) makes "no avoidable cliff" a property CI
  checks on every pull request, at the estimate level, without timing noise
  (ba-2024-cert); the measured sweep (E4b) checks the machine;
- memtest's budget boundary already reports declared vs true minimum per kernel (m3-10);
  a ratio far above 1 is a refusal users hit for nothing and should fail, not only print;
- the capacity curve should be aggregated with performance profiles that count OOM and
  refusal as data (dolan-2002-profiles), report the stress-test dual
  (iosup-2016-graphalytics) and a budget form of COST (mcsherry-2015-cost);
- memory integrated over time (GiB·s) is the metric that rewards using more memory for a
  shorter time and penalizes holding memory that does not help (m9-17; § 5.4).

**Architecture quality.** Three structural lessons with file references:
- Test oracles stay cheap to extend when each is generic over a small per-system interface
  (sqlancer-2026: `TestOracle`; NoREC 227, TLP 206, CERT 133 lines; providers per DBMS).
  m3-16 should follow it over the existing kernel plug-in (`oracle/src/plugin.rs`).
- One byte-driven graph generator for proptest, fuzzing and memtest gives one reducer and
  valid shrunk graphs (maciver-2020-hypothesis, dutra-2023-formatfuzzer).
- A determinism class per kernel in the capability sheet (§ 2.3) lets the planner choose
  physical strategies for unique-answer kernels without a review per strategy; only
  order-sensitive kernels carry the fixed-tree and exact-sum constraints.

## 9. Answers to QUESTIONS.md, where this area applies

- **Does it keep its guarantees (correctness, safety, reliability, reproducibility,
  portability)?** Reproducibility: yes at the mechanism level, at the cheapest known cost
  per operation (§ 2.1); holes are narrow (hub order probe, R15e cross-platform hashes,
  FTZ probe). Correctness: the oracle is strong where references run; its invariants are
  weaker than they look where they are the only check (§ 3.1). Safety: unsafe code is small
  and Miri-checked except the NEON and `simd128` paths (§ 4.2); readers lack a hang bound
  and release builds wrap integers silently (§ 4.1). Reliability: crash consistency is
  modelled well for one file; lost synced writes, multi-file and post-failed-sync cases are
  untested (§ 4.5). Measurement: the regression gate as built would raise false alarms on
  about half the cases (§ 5.1).
- **Does every piece of complexity have a measurable benefit?** In this area the measured
  costs are small (ExactSum's fixed cost, 4% when per block; reproducible sums median 0.8%
  in stelz-2025-bitrepro) except deterministic Leiden (2.4–3.0×); like-for-like
  synchronous clustering elsewhere pays about 1.2× (§ 2.2), so part of our price is likely
  reducible, but where it goes is not yet measured (E1). Energy measurement does not pay on this host (§ 5.4).
- **Determinism at least cost, without weakening the contract.** Keep the contract; the
  mechanisms are already the cheapest known; spend the effort on Leiden's rounds (E1) and
  ExactSum's fixed cost (E2); name the three kernel classes in ADR 0014.
- **Decisions before 0.1 to avoid rework.** (1) The gate rule of m3-12 before any published
  number (§ 5.1). (2) The m8-03 protocol amendments (§ 5.3). (3) Parquet's own bounds in
  m2-06's acceptance before it ships (§ 4.1). (4) Supply-chain basics before the first
  release: unused-dependency check, branch protection (owner), one effect scan (§ 4.4).
  (5) The kernel classes in the determinism contract and the capability sheet (§ 2.3).
- **What goes to 0.2 and later.** Energy (owner access or a meter); OSS-Fuzz; reproducible
  binary builds at the first binary release; cargo-vet audits.
- **Which issues to drop, merge, simplify or defer.** Merge the three certificate fixes into
  m3-16 or a sibling; split m9-17 into "CPU-seconds and GiB·s" (cheap, now) and "energy"
  (deferred until access); m3-34 and m3-36 are engineering chores outside the literature.
- **Graphalytics as a goal beside 0.1.** Supported: it is a workload with validation and
  failure rules (iosup-2016-graphalytics), not evidence of a general lead; its algorithm set
  misses core numbers and triangles (meng-2025-revisiting).

## 10. Takeaways that would change a decision

Each cites the primary source as read in the card; second reading by the coordinator or the
coherence pass is still required (PROTOCOL.md rule 3). "Read" gives the depth of the
sources behind each takeaway after round 2; code facts were re-checked on `origin/main`
165e8b75.

| # | Takeaway | Primary source (card: place) | Read | Our code (checked) | Change |
|---|---|---|---|---|---|
| T1 | The regression gate's δ from one A/A run gives ≈ 50% per-case false alarms (arithmetic; E5 measures it); gate on paired rounds inside one run with three verdicts | kalibera-2012-effectsize § 8.3; laaber-2019-microbenchmarking § 5.3, § 6.1; vanderkouwe-2018-crimes C3/E3 (by analogy) | **full** (all three) | `bench/src/harness/compare.rs` l. 219–222 | m3-12 gate rule |
| T2 | Invariants accept wrong SSSP (zero-weight cycles), over-merged WCC, too-small core numbers | mcconnell-2011-certifying § 2.2, § 2.4 and Fig. 4 | **partial**: § 1–3, 5.3–7, 9.7–10.1 read; the unread sections treat other problems. The takeaway rests mainly on our code, which needs no paper | `oracle/src/invariants.rs` l. 97–106, 515–565 | m3-16 scope |
| T3 | Estimate-only monotonicity testing finds optimizer issues without timing noise | ba-2024-cert § 4 (Tables 3–4) | **full** | `kernels/src/planner/mod.rs` `Estimate`, `Plan` | m3-10 or a new planner-test issue |
| T4 | **Corrected in round 2.** Like for like, deterministic synchronous clustering costs 1.16–1.24× its asynchronous version at 64 cores with about 200 sub-rounds per pass (not 1.15× with 1–16); so our 2.4–3.0× is not a law, and the number of sub-rounds is not the lever. Measure where the time goes first | krause-2025-detjet § 6, § 7.2; gottesburen-2022-deterministic § 4.4, § 4.6; r3-communities synthesis § 2.5 | gottesburen **full**; krause **partial here** (§ 1, 6, 7, App. B; § 2–5 skimmed), **full in r3** | `community/src/level.rs` l. 584 (64–128 sub-rounds); `9f0476a5d069:lab/m1-04-det-leiden-scaling` (via r3) | ADR 0014 trigger judged only after r3's E1 (phase profile, swap prevention) |
| T5 | Readers have no hang bound; release builds wrap silently; use a deterministic work counter, not wall time, as the hang oracle | wei-2018-singularity § 6; petsios-2017-slowfuzz § 2.1; dietz-2012-overflow | **full** (all three) | `tools/fuzz.sh` l. 30, 72 (no `-timeout`); `Cargo.toml` `[profile.release]` (no `overflow-checks`) | m2-30; reader rule list |
| T6 | arrow-rs has open hostile-input bugs and no fuzz targets, and does not treat panics or infinite loops as vulnerabilities | arrow-rs issues #10921, #12495, #5332, #9742 and SECURITY.md at 76d0ac0b; zheng-2023-rust Table 3, § 5 | issues and SECURITY.md **re-read by the lead**; zheng **partial** (method, Tables 1, 3, 7, § 5) | m2-06 not built | m2-06 acceptance |
| T7 | Energy on this host is root-only, modelled, without DRAM | lipp-2021-platypus § VI; raffin-2024-rapl-software § III-A, § VI; schone-2021-zen2 § VII | raffin **full**; lipp **partial** (the attack sections do not bear on it); schone **partial** here, full in the 2026-11 review | `/sys/class/powercap/.../energy_uj` permission denied | m9-17 split |
| T8 | Gamera's 30/39 come from fusing or partitioning query patterns, not from splitting the graph | zhuang-2023-gamera Table 6 | **full** | m3-16 "Why", sota-testing.md § 2 | correct the plan's evidence |

## 11. Coverage, saturation and open doubts

**Covered.** Every gap the earlier reviews named for numerics, testing and measurement is
read again at its source or listed in `missing.md` (8 sources). New ground: deterministic
parallelism and its cost, certifying algorithms, SQLancer's oracles and CERT, Rust safety
studies and tools, supply chain, energy on AMD, aggregation by performance profiles.

**Not covered, or only partly.** The OpenAlex two-hop graphs were run by the coordinator
and triaged in round 2 (search-log row 13); about 30 rows stay `pending` in queue.md, none
expected to change a decision (the reasons are in each row). Full reads are 45 of 114
cards; 63 are partial reads of the method and the result tables that the takeaways use.
The coordinator's target for this review (15–25 full reads per area) is met; PROTOCOL.md's
original 50 is not, and the coverage is stated here as the coordinator asked. Still
partial behind a decision: mcconnell-2011-certifying (T2) and krause-2025-detjet (T4, read
in full by r3), each with its reason in § 10.

**Search passes.** Pass 1: seeds plus one-hop Semantic Scholar snowball on four seed files
(search-log rows 2, 6, 10, 11). Pass 2: different query families (adjacent-community
terms, negative and reproduction terms) on arXiv and Crossref (rows 7–9). Pass 3 (round 2):
the coordinator's OpenAlex two-hop graphs, backward and forward from the same four seed
files (row 13). Pass 3 found no new technique that changes a decision; its one refinement
(change-point detection needs about 50 points) narrows § 5.1. Passes 2 and 3 used
different query families and both came up empty for decision-changing techniques.

**Saturation: declared**, by PROTOCOL.md's stopping rule, with two limits stated: Semantic
Scholar's keyword pass 2 was rate-limited (row 8), and the frontier rows marked `pending` in
queue.md were triaged by title and abstract, not read. The unexpanded frontier is: Fawkes
(durability oracle) and fault injection on error paths for m2-29; STADS residual risk for
fuzz claims; "Don't Panic!" for panics as DoS; the four graph-DB oracle rows for m7.

**Anti-echo-chamber checks.**
- Seeds span project-specific (our ADR, earlier reviews), seminal (QuickCheck 2000,
  McKeeman 1998, Fleming–Wallace 1986, Kalibera–Jones 2013) and recent (2025–2026) works:
  done.
- Adjacent communities: phylogenetics (stelz-2025-bitrepro), deep learning
  (shanmugavelu-2024-nonassociativity), databases (SQLancer family, CERT, Müller), climate
  models (hallberg-2014-integer, vokhmintsev-2026-bitwise), ML energy (MLPerf Power),
  formal verification (SV-COMP's BenchExec, beyer-2019-reliable): done.
- Negative and reproduction work: vokhmintsev-2026-bitwise, zhao-2026-replication,
  schloegel-2024-sok-fuzzing (eight fuzzing papers re-run, claims not fully reproduced),
  the D1 re-check that found six errors in the earlier measurement review, and r3's
  correction of T4 from another area's full reads: done. The T4 correction is the one case
  where a full read changed a takeaway in this area.
- Rejected near-misses re-inspected: EMI compiler validation (its idea is covered by R12);
  accuracy-oriented summation (not reproducibility; the numerics citation graph is mostly
  this family, rejected again in round 2); LLM oracles and LLM-written tests (no evidence):
  criteria hold.
- Dominance: the testing sub-area leans on one group (Rigger and co-authors: PQS, TLP,
  NoREC, CERT, GSlicer, GraphFuzz, GraphGenie, DQP, intramorphic, coverage). Stated reason:
  they are the group that publishes test oracles for query and graph engines; Segura, Chen,
  Just, Groce, Claessen–Hughes, McKeeman and Schloegel et al. balance the method side. The
  measurement sub-area leans on the Kalibera–Jones / Laaber / Bulej / Traini line; Daly and
  Costa et al. (industry data) and Beyer et al. (verification tools) balance it.

**Open doubts.** Whether Zen 4's RAPL behaves like Zen 2's or Zen 3's (no Zen 4 accuracy
study exists that we found); whether the 4% ExactSum cost was the accumulator or the
per-block allocation; where deterministic Leiden's time goes per sub-round (decide,
barrier, commit), which only r3's E1 profile can show; whether the paired in-run gate's
false-alarm rate on our data is near the 5% that Laaber et al. reached (E5).

