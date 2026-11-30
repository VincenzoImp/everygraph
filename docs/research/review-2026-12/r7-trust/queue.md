# r7-trust: queue

## Scope

**Question.** What does the state of the art say about keeping Everygraph's guarantees —
correct results, bit-identical results at least cost, safety on hostile input, and honest
numbers — and which decisions should change before 0.1?

**Sub-areas and terms.**
- Numerics and determinism: reproducible summation, binned/pre-rounded accumulators,
  superaccumulators, Kulisch, fixed point, order-invariant sums, FMA/contraction, libm and
  correct rounding, counter-based RNG, splittable RNG, deterministic parallelism, internal
  vs external determinism, deterministic reservations, deterministic scheduling (Galois
  DIG), order-sensitive vs unique-answer kernels, bit-reproducibility across core counts
  (adjacent: HPC climate, phylogenetics, deep learning).
- Testing: test oracles, differential testing, metamorphic testing, query partitioning
  (TLP), non-optimizing reference (NoREC), graph cutting, certifying algorithms,
  property-based testing, test-case reduction, targeted PBT, swarm testing, fuzzing
  evaluation, output feedback, performance/resource fuzzing, mutation testing,
  deterministic simulation, crash consistency, fault injection.
- Security of readers: LangSec, decompression bombs, allocation from declared sizes,
  integer overflow, Rust memory-safety bugs, unsafe Rust patterns, Miri, OSS-Fuzz, supply
  chain (taxonomy, malicious packages, reproducible builds, signing).
- Measurement: benchmark statistics, interleaving (RMIT), ordering and layout bias,
  warm-up, regression detection, fair comparison, graph-benchmark faults, Graphalytics,
  COST, aggregation (means, performance profiles, Pareto), energy (RAPL, AMD).

**Inclusion.** Peer-reviewed papers, arXiv preprints with method and evaluation,
specifications and official documentation, and code artefacts that the decision depends
on. Works that state a measured cost, a bug yield, or a rule we would adopt.

**Exclusion.** GPU-only numerics (no GPU in the contract, ADR 0014: "CPU vs GPU not
promised"); dense linear-algebra reproducibility (no dense LA in the plan); hardware
accumulators with no portable access; query-language testing for full GQL/Cypher (m9-03
only); clouds and distributed benchmarking beyond what transfers to one machine;
duplicates; marketing pages.

**Review scale.** full survey (50+ works where literature exists).

**Stopping rule.** Two search passes in a row with different query families and a
backward/forward snowball from the five most relevant works per sub-area yield no new
technique that changes a decision; anti-echo-chamber checks run (PROTOCOL.md). If the
budget ends first, the unexpanded frontier stays as `pending` rows below.

## Candidates

| title | id | found via | decision |
|---|---|---|---|
| Algorithms for Efficient Reproducible Floating Point Summation | 10.1145/3389360 | seed list / earlier review / citation graph (card `ahrens-2020-binned`, read: full) | accepted |
| Designing Bit-Reproducible Portable High-Performance Applications | 10.1109/IPDPS.2014.127 | seed list / earlier review / citation graph (card `arteaga-2014-bitrep`, read: full) | accepted |
| CERT: Finding Performance Issues in Database Systems Through the Lens of Cardinality Estimation | 10.1145/3597503.3639076 | seed list / earlier review / citation graph (card `ba-2024-cert`, read: full) | accepted |
| RUDRA: Finding Memory Safety Bugs in Rust at the Ecosystem Scale | 10.1145/3477132.3483570 | seed list / earlier review / citation graph (card `bae-2021-rudra`, read: partial) | accepted |
| Internally deterministic parallel algorithms can be fast | 10.1145/2145816.2145840 | seed list / earlier review / citation graph (card `blelloch-2012-internal`, read: full) | accepted |
| Parallel Programming Must Be Deterministic by Default | none | seed list / earlier review / citation graph (card `bocchino-2009-default`, read: full) | accepted |
| Correctly Rounded Evaluation of a Function: Why, How, and at What Cost? | 10.1145/3747840 | seed list / earlier review / citation graph (card `brisebarre-2025-correctrounding`, read: inaccessible) | missing |
| Numerical reproducibility for the parallel reduction on multi- and many-core architectures | 10.1016/j.parco.2015.09.001 | seed list / earlier review / citation graph (card `collange-2015-exblas`, read: code) | accepted |
| Parallel Reproducible Summation | 10.1109/TC.2014.2345391 | seed list / earlier review / citation graph (card `demmel-2015-reproducible`, read: full) | accepted |
| An Empirical Study of OSS-Fuzz Bugs | 10.1109/MSR52588.2021.00026 | seed list / earlier review / citation graph (card `ding-2021-ossfuzz`, read: partial) | accepted |
| Benchmarking Optimization Software with Performance Profiles | 10.1007/s101070100263 | seed list / earlier review / citation graph (card `dolan-2002-profiles`, read: full) | accepted |
| Accuracy of Mathematical Functions in Single, Double, Double Extended, and Quadruple Precision | none | seed list / earlier review / citation graph (card `gladman-2026-libm`, read: partial) | accepted |
| Deterministic Parallel Hypergraph Partitioning | 10.1007/978-3-031-12597-3_19 | seed list / earlier review / citation graph (card `gottesburen-2022-deterministic`, read: full) | accepted |
| An order-invariant real-to-integer conversion sum | 10.1016/j.parco.2014.04.007 | seed list / earlier review / citation graph (card `hallberg-2014-integer`, read: full) | accepted |
| LDBC Graphalytics: A Benchmark for Large-Scale Graph Analysis on Parallel and Distributed Platforms | 10.14778/3007263.3007270 | seed list / earlier review / citation graph (card `iosup-2016-graphalytics`, read: partial) | accepted |
| Detecting Logic Bugs in Graph Database Management Systems via Injective and Surjective Graph Query Transformation | 10.1145/3597503.3623307 | seed list / earlier review / citation graph (card `jiang-2024-graphgenie`, read: partial) | accepted |
| Miri: Practical Undefined Behavior Detection for Rust | 10.1145/3776690 | seed list / earlier review / citation graph (card `jung-2026-miri`, read: partial) | accepted |
| Deterministic Parallel High-Quality Hypergraph Partitioning | 10.1137/1.9781611979084.17 (Crossref also returns 10.1137/1.9781611978759.17 with the same metadata) | seed list / earlier review / citation graph (card `krause-2025-detjet`, read: partial) | accepted |
| SoK: Taxonomy of Attacks on Open-Source Software Supply Chains | 10.1109/SP46215.2023.10179304 | seed list / earlier review / citation graph (card `ladisa-2023-supply-chain`, read: partial) | accepted |
| Reproducible Builds: Increasing the Integrity of Software Supply Chains | 10.1109/MS.2021.3073045 | seed list / earlier review / citation graph (card `lamb-2022-reproducible`, read: full) | accepted |
| Random numbers for parallel computers: Requirements and methods, with emphasis on GPUs | 10.1016/j.matcom.2016.05.005 | seed list / earlier review / citation graph (card `lecuyer-2017-parallelrng`, read: inaccessible) | missing |
| PLATYPUS: Software-based Power Side-Channel Attacks on x86 | 10.1109/SP40001.2021.00063 | seed list / earlier review / citation graph (card `lipp-2021-platypus`, read: partial) | accepted |
| Test-Case Reduction via Test-Case Generation: Insights from the Hypothesis Reducer | 10.4230/LIPIcs.ECOOP.2020.13 | seed list / earlier review / citation graph (card `maciver-2020-hypothesis`, read: partial) | accepted |
| Finding Logic Bugs in Graph-processing Systems via Graph-cutting (GSlicer) | 10.1145/3725300 | seed list / earlier review / citation graph (card `mang-2025-graph-cutting`, read: code) | accepted |
| Certifying Algorithms | 10.1016/j.cosrev.2010.09.009 | seed list / earlier review / citation graph (card `mcconnell-2011-certifying`, read: partial) | accepted |
| Reproducible Floating-Point Aggregation in RDBMSs | 10.1109/ICDE.2018.00098 | seed list / earlier review / citation graph (card `muller-2018-aggregation`, read: full) | accepted |
| Fast exact summation using small and large superaccumulators | arXiv:1505.05571 | seed list / earlier review / citation graph (card `neal-2015-superaccumulators`, read: full) | accepted |
| Deterministic Galois: On-demand, Portable and Parameterless | 10.1145/2541940.2541964 | seed list / earlier review / citation graph (card `nguyen-2014-dig`, read: full) | accepted |
| Backstabber's Knife Collection: A Review of Open Source Software Supply Chain Attacks | 10.1007/978-3-030-52683-2_2 | seed list / earlier review / citation graph (card `ohm-2020-backstabber`, read: partial) | accepted |
| Dissecting the software-based measurement of CPU energy consumption: a comparative analysis | arXiv:2401.15985 | seed list / earlier review / citation graph (card `raffin-2024-rapl-software`, read: partial) | accepted |
| Detecting Optimization Bugs in Database Engines via Non-Optimizing Reference Engine Construction | 10.1145/3368089.3409710 | seed list / earlier review / citation graph (card `rigger-2020-norec`, read: partial) | accepted |
| Testing Database Engines via Pivoted Query Synthesis | s2 title match (USENIX OSDI 2020, open access) | seed list / earlier review / citation graph (card `rigger-2020-pqs`, read: abstract) | accepted |
| Finding Bugs in Database Systems via Query Partitioning | 10.1145/3428279 | seed list / earlier review / citation graph (card `rigger-2020-tlp`, read: partial) | accepted |
| Parallel random numbers: as easy as 1, 2, 3 | 10.1145/2063384.2063405 | seed list / earlier review / citation graph (card `salmon-2011-philox`, read: full) | accepted |
| Impacts of floating-point non-associativity on reproducibility for HPC and deep learning applications | 10.1109/SCW63240.2024.00028 | seed list / earlier review / citation graph (card `shanmugavelu-2024-nonassociativity`, read: full) | accepted |
| Phase-concurrent hash tables for determinism | 10.1145/2612669.2612687 | seed list / earlier review / citation graph (card `shun-2014-phaseconcurrent`, read: full) | accepted |
| Fast splittable pseudorandom number generators | 10.1145/2660193.2660195 | seed list / earlier review / citation graph (card `steele-2014-splitmix`, read: full) | accepted |
| Bit-Reproducible Phylogenetic Tree Inference under Varying Core-Counts via Reproducible Parallel Reduction Operators | 10.1101/2025.06.02.656320 | seed list / earlier review / citation graph (card `stelz-2025-bitrepro`, read: partial) | accepted |
| Bitwise Reproducibility as an Incomplete Correctness Signal: A Structural Audit for Parallel Spectral GCMs | 10.31223/X5FF5T | seed list / earlier review / citation graph (card `vokhmintsev-2026-bitwise`, read: abstract) | accepted (card kept as a negative-view check; rejected as evidence) |
| Revealing Floating-Point Accumulation Orders in Software/Hardware Implementations | none (USENIX open proceedings) | seed list / earlier review / citation graph (card `xie-2025-fprev`, read: full) | accepted |
| Memory-Safety Challenge Considered Solved? An In-Depth Study with All Rust CVEs | 10.1145/3466642 | seed list / earlier review / citation graph (card `xu-2021-rust-cves`, read: partial) | accepted |
| GraphFuzz: Automated Testing of Graph Algorithm Implementations with Differential Fuzzing and Lightweight Feedback | arXiv:2502.15160 | seed list / earlier review / citation graph (card `yan-2025-graphfuzz`, read: full) | accepted |
| Deterministic parallel random-number generation for dynamic-multithreading platforms (DotMix) | 10.1145/2145816.2145841 | s2-numerics (fwd of Salmon 2011) | pending: pedigree-keyed RNG; our key schema already names draws by entity, low priority |
| BiPart: a parallel and deterministic hypergraph partitioner | 10.1145/3437801.3441611 | s2-numerics | pending: a second deterministic-partitioning cost point beside DetJet |
| Deterministic Parallel High-Quality Hypergraph Partitioning | arXiv:2504.12013 | s2-numerics | accepted (read as card `krause-2025-detjet`) |
| High-Precision Anchored Accumulators for Reproducible Floating-Point Summation | 10.1109/ARITH.2017.20 | s2-numerics | pending: alternative exact accumulator; ExactSum already exact |
| Multi-level parallel multi-layer block reproducible summation algorithm | 10.1016/j.parco.2023.102996 | s2-numerics | rejected: MPI/HPC summation, no new mechanism for one machine beyond ReproBLAS |
| A Class of Fast and Accurate Summation Algorithms | 10.1137/19M1257780 | s2-numerics | rejected: accuracy, not reproducibility |
| Toward Accurate and Fast Summation | 10.1145/3544488 | s2-numerics | pending: possible faster exact sum for the ExactSum fixed-cost fix |
| Revealing Floating-Point Accumulation Orders in Software/Hardware Implementations | arXiv:2411.00442 | s2-numerics | rejected: duplicate of FPRev (card `xie-2025-fprev`) |
| Comparison of Reproducible Parallel Preconditioned BiCGSTAB Algorithm | 10.1145/3578178.3578234 | s2-numerics | rejected: Krylov solvers out of scope (no dense or iterative LA in the plan) |
| RepDL: Bit-level Reproducible Deep Learning Training and Inference | arXiv:2510.09180 | s2-numerics | pending: adjacent community (DL); check only for cost numbers of deterministic kernels |
| ConDRust: Scalable Deterministic Concurrency from Verifiable Rust Programs | 10.4230/LIPIcs.ECOOP.2023.33 | s2-numerics | pending: Rust deterministic concurrency; possible fit with `core::par` |
| Reproducibility, Replicability, and Repeatability: A survey of reproducible research | arXiv:2402.07530 | s2-numerics | rejected: general survey, no mechanism |
| Benchmarking Data Science: 12 Ways to Lie With Statistics and Performance | 10.1109/MC.2022.3152681 | s2-numerics | pending: measurement checklist; compare with van der Kouwe |
| Deterministic LLM inference across GPU kernels; CertiSum MXFP4; The Integer Alibi | arXiv:2609.00363, 2611.21584, 2608.13756 | s2-numerics | rejected: GPU and low-precision ML, out of scope (no GPU in the contract) |
| Automated Discovery of Test Oracles for Database Management Systems Using LLMs | 10.1145/3802017 | s2-testing | rejected: LLM-generated oracles; the earlier review found no evidence they beat relations derived from a written semantics |
| Programmable Property-Based Testing | 10.1145/3828685 | s2-testing | pending: PBT generator design |
| Testing Graph Database Systems with Graph-State Persistence Oracle | 10.1145/3650212.3680311 | s2-testing | pending: graph-DB oracle; relevant to m7 queries only |
| Dinkel: State-Aware and Granular Framework for Validating Graph Databases | 10.14778/3797919.3797928 | s2-testing | pending: graph-DB, m7 only |
| Keep It Simple: Testing Databases via Differential Query Plans | 10.1145/3654991 | s2-testing | pending (sent to helper B): differential plans = our forced regimes |
| Testing Gremlin-Based Graph Database Systems via Query Disassembling | 10.1145/3650212.3680392 | s2-testing | rejected: Gremlin-specific |
| Testing Graph Databases via Transformations Between Fixed-Length and Variable-Length Patterns | 10.14778/3819518.3819547 | s2-testing | pending: variable-length paths relate to k-hop queries (m7) |
| Intramorphic Testing: A New Approach to the Test Oracle Problem | arXiv:2210.11228 | s2-testing | pending (sent to helper B) |
| Etna: An Evaluation Platform for Property-Based Testing | arXiv:2603.27002 | s2-testing | pending (sent to helper B): measures generator strength |
| Metamorphic Coverage | arXiv:2508.16307 | s2-testing | pending (sent to helper B) |
| Property-based testing in Python: empirical insights | 10.1007/s10664-026-10953-w | Crossref pass 2 | pending |
| APOLLO: Automatic Detection and Diagnosis of Performance Regressions in Database Systems | 10.14778/3357377.3357382 | s2-testing (back of CERT) | pending: performance regressions across versions; relates to the m3-12 gate |
| Understanding Query Optimization Bugs in Graph Database Systems | 10.1145/3779212.3790244 | s2-testing | pending: m7 |
| Compiler validation via equivalence modulo inputs | 10.1145/2594291.2594334 | s2-testing | rejected: compilers; the EMI idea is covered by NoREC and relations |
| Testing Database Engines via Query Plan Guidance | arXiv:2312.17510 | s2-testing; Rigger's site | pending |
| Ephyra; LLM-written PBT studies (2026) | arXiv:2611.23282, 2610.34487 | s2-testing | rejected: LLM test generation, no evidence over written properties |
| Reproducibility Report for ACM SIGMOD 2025 Paper: Clementi | 10.1145/3785021.3787982 | Crossref pass 2 | pending: one sample of the reproduction-report family (negative-result check) |
| Citation-graph passes on OpenAlex (2 hops, four seed files) | citegraph/seeds-*.txt | brief | pending: OpenAlex budget spent; the coordinator runs them with a key |
| Semantic Scholar one-hop passes for the security and measurement seeds | citegraph/seeds-{security,measurement}.txt | brief | pending: running when this checkpoint was cut; rate-limited |
