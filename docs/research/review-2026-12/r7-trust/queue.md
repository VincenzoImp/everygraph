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
| Conducting repeatable experiments in highly variable cloud computing environments | 10.1145/3030207.3030229 | seeds, earlier reviews, citation graph or helpers' searches (card `abedi-2017-rmit`, read: full) | accepted |
| Algorithms for Efficient Reproducible Floating Point Summation | 10.1145/3389360 | seeds, earlier reviews, citation graph or helpers' searches (card `ahrens-2020-binned`, read: full) | accepted |
| Designing Bit-Reproducible Portable High-Performance Applications | 10.1109/IPDPS.2014.127 | seeds, earlier reviews, citation graph or helpers' searches (card `arteaga-2014-bitrep`, read: full) | accepted |
| CERT: Finding Performance Issues in Database Systems Through the Lens of Cardinality Estimation | 10.1145/3597503.3639076 | seeds, earlier reviews, citation graph or helpers' searches (card `ba-2024-cert`, read: full) | accepted |
| Keep It Simple: Testing Databases via Differential Query Plans | 10.1145/3654991 | seeds, earlier reviews, citation graph or helpers' searches (card `ba-2024-dqp`, read: partial) | accepted |
| Metamorphic Coverage | 10.1145/3832104 | seeds, earlier reviews, citation graph or helpers' searches (card `ba-2026-coverage`, read: partial) | accepted |
| RUDRA: Finding Memory Safety Bugs in Rust at the Ecosystem Scale | 10.1145/3477132.3483570 | seeds, earlier reviews, citation graph or helpers' searches (card `bae-2021-rudra`, read: partial) | accepted |
| Virtual machine warmup blows hot and cold | 10.1145/3133876 | seeds, earlier reviews, citation graph or helpers' searches (card `barrett-2017-warmup`, read: partial) | accepted |
| The GAP Benchmark Suite | arXiv:1508.03619 | seeds, earlier reviews, citation graph or helpers' searches (card `beamer-2015-gap`, read: full) | accepted |
| Internally deterministic parallel algorithms can be fast | 10.1145/2145816.2145840 | seeds, earlier reviews, citation graph or helpers' searches (card `blelloch-2012-internal`, read: full) | accepted |
| Parallel Programming Must Be Deterministic by Default | s2:756940aa22386c473e2eda967b6579c988f2e0da | seeds, earlier reviews, citation graph or helpers' searches (card `bocchino-2009-default`, read: full) | accepted |
| Specifying and Checking File System Crash-Consistency Models | 10.1145/2872362.2872406 | seeds, earlier reviews, citation graph or helpers' searches (card `bornholt-2016-ferrite`, read: partial) | accepted |
| Curing the Vulnerable Parser: Design Patterns for Secure Input Handling | s2:76032a3c02e77bf979312b5c25d65ba9fc36c8e7 (DBLP journals/usenix-login/BratusHHLMPS17) | seeds, earlier reviews, citation graph or helpers' searches (card `bratus-2017-parser`, read: full) | accepted |
| Correctly Rounded Evaluation of a Function: Why, How, and at What Cost? | 10.1145/3747840 | seeds, earlier reviews, citation graph or helpers' searches (card `brisebarre-2025-correctrounding`, read: full, owner download, late papers f) | accepted |
| Duet benchmarking: improving measurement accuracy in the cloud | 10.1145/3358960.3379132 | seeds, earlier reviews, citation graph or helpers' searches (card `bulej-2020-duet`, read: full) | accepted |
| Robust benchmarking in noisy environments | arXiv:1608.04295 | seeds, earlier reviews, citation graph or helpers' searches (card `chen-2016-robust`, read: partial) | accepted |
| Metamorphic Testing: A Review of Challenges and Opportunities | 10.1145/3143561 | seeds, earlier reviews, citation graph or helpers' searches (card `chen-2018-metamorphic`, read: partial) | accepted |
| QuickCheck: A Lightweight Tool for Random Testing of Haskell Programs | 10.1145/351240.351266 | seeds, earlier reviews, citation graph or helpers' searches (card `claessen-2000-quickcheck`, read: full) | accepted |
| Numerical reproducibility for the parallel reduction on multi- and many-core architectures | 10.1016/j.parco.2015.09.001 | seeds, earlier reviews, citation graph or helpers' searches (card `collange-2015-exblas`, read: full, owner download 2026-11-30) | accepted |
| STABILIZER: statistically sound performance evaluation | 10.1145/2451116.2451141 | seeds, earlier reviews, citation graph or helpers' searches (card `curtsinger-2013-stabilizer`, read: partial) | accepted |
| The use of change point detection to identify software performance regressions in a continuous integration system | 10.1145/3358960.3375791 | seeds, earlier reviews, citation graph or helpers' searches (card `daly-2020-changepoint`, read: full) | accepted |
| Evaluating the Influence of Measurement Frequency on Energy Readings Using Intel RAPL and NVIDIA NVML | s2:13f556733c4c9e32afcc6299e890d0b0b2c7620a (title and first author only) | seeds, earlier reviews, citation graph or helpers' searches (card `dauner-2026-sampling`, read: partial) | accepted |
| Parallel Reproducible Summation | 10.1109/TC.2014.2345391 | seeds, earlier reviews, citation graph or helpers' searches (card `demmel-2015-reproducible`, read: full) | accepted |
| Understanding Integer Overflow in C/C++ | 10.1109/ICSE.2012.6227142 | seeds, earlier reviews, citation graph or helpers' searches (card `dietz-2012-overflow`, read: full) | accepted |
| An Empirical Study of OSS-Fuzz Bugs | 10.1109/MSR52588.2021.00026 | seeds, earlier reviews, citation graph or helpers' searches (card `ding-2021-ossfuzz`, read: partial) | accepted |
| Benchmarking Optimization Software with Performance Profiles | 10.1007/s101070100263 | seeds, earlier reviews, citation graph or helpers' searches (card `dolan-2002-profiles`, read: full) | accepted |
| Avoiding the ordering trap in systems performance measurement | s2:dee0652584849bfa914cd1c009bea949ccec4d5b (DBLP conf/usenix/DuplyakinRISJTM23) | seeds, earlier reviews, citation graph or helpers' searches (card `duplyakin-2023-ordering`, read: partial) | accepted |
| FormatFuzzer: Effective Fuzzing of Binary File Formats | 10.1145/3628157 | seeds, earlier reviews, citation graph or helpers' searches (card `dutra-2023-formatfuzzer`, read: partial) | accepted |
| A better zip bomb | s2:c1087b6f404403390ca59bded1e52f7cb8de1422 (DBLP conf/woot/Fifield19) | seeds, earlier reviews, citation graph or helpers' searches (card `fifield-2019-zipbomb`, read: full) | accepted |
| Redundancy Does Not Imply Fault Tolerance: Analysis of Distributed Storage Reactions to Single Errors and Corruptions | s2:4bbd9d77460a14a628119d05332360c5d78df8d3 | seeds, earlier reviews, citation graph or helpers' searches (card `ganesan-2017-cords`, read: partial) | accepted |
| Statistically rigorous Java performance evaluation | 10.1145/1297027.1297033 | seeds, earlier reviews, citation graph or helpers' searches (card `georges-2007-rigorous`, read: partial) | accepted |
| Accuracy of Mathematical Functions in Single, Double, Double Extended, and Quadruple Precision | none fetched (Semantic Scholar rate-limited, OpenAlex daily budget spent); author page members.loria.fr/PZimmermann/papers/accuracy.pdf | seeds, earlier reviews, citation graph or helpers' searches (card `gladman-2026-libm`, read: partial) | accepted |
| Property-Based Testing in Practice | 10.1145/3597503.3639581 | seeds, earlier reviews, citation graph or helpers' searches (card `goldstein-2024-pbt`, read: partial) | accepted |
| Deterministic Parallel Hypergraph Partitioning | 10.1007/978-3-031-12597-3_19 | seeds, earlier reviews, citation graph or helpers' searches (card `gottesburen-2022-deterministic`, read: full) | accepted |
| Swarm Testing | 10.1145/2338965.2336763 | seeds, earlier reviews, citation graph or helpers' searches (card `groce-2012-swarm`, read: full) | accepted |
| EIO: Error Handling is Occasionally Correct | s2:232ac001bcd047ae90735980c2f913bd0aef9bd9 (DBLP conf/fast/GunawiRAAL08) | seeds, earlier reviews, citation graph or helpers' searches (card `gunawi-2008-eio`, read: partial) | accepted |
| An order-invariant real-to-integer conversion sum | 10.1016/j.parco.2014.04.007 | seeds, earlier reviews, citation graph or helpers' searches (card `hallberg-2014-integer`, read: full) | accepted |
| Fine-Grained Application Energy and Power Measurements on the Frontier Exascale System | 10.1145/3757348.3757363 | seeds, earlier reviews, citation graph or helpers' searches (card `hernandez-2025-frontier`, read: partial) | accepted |
| Scientific benchmarking of parallel computing systems: twelve ways to tell the masses when reporting performance results | 10.1145/2807591.2807644 | seeds, earlier reviews, citation graph or helpers' searches (card `hoefler-2015-benchmarking`, read: partial) | accepted |
| GDsmith: Detecting Bugs in Cypher Graph Database Engines | 10.1145/3597926.3598046 | seeds, earlier reviews, citation graph or helpers' searches (card `hua-2023-gdsmith`, read: partial) | accepted |
| LDBC Graphalytics: A Benchmark for Large-Scale Graph Analysis on Parallel and Distributed Platforms | 10.14778/3007263.3007270 | seeds, earlier reviews, citation graph or helpers' searches (card `iosup-2016-graphalytics`, read: partial) | accepted |
| Detecting Logic Bugs in Graph Database Management Systems via Injective and Surjective Graph Query Transformation | 10.1145/3597503.3623307 | seeds, earlier reviews, citation graph or helpers' searches (card `jiang-2024-graphgenie`, read: partial) | accepted |
| Miri: Practical Undefined Behavior Detection for Rust | 10.1145/3776690 | seeds, earlier reviews, citation graph or helpers' searches (card `jung-2026-miri`, read: partial) | accepted |
| Are Mutants a Valid Substitute for Real Faults in Software Testing? | 10.1145/2635868.2635929 | seeds, earlier reviews, citation graph or helpers' searches (card `just-2014-mutants`, read: full) | accepted |
| Quantifying performance changes with effect size confidence intervals | arXiv:2007.10899 | seeds, earlier reviews, citation graph or helpers' searches (card `kalibera-2012-effectsize`, read: full, round 2) | accepted |
| Rigorous benchmarking in reasonable time | 10.1145/2464157.2464160 | seeds, earlier reviews, citation graph or helpers' searches (card `kalibera-2013-rigorous`, read: full) | accepted |
| Testing Graph Database Engines via Query Partitioning (GDBMeter) | 10.1145/3597926.3598044 | seeds, earlier reviews, citation graph or helpers' searches (card `kamm-2023-gdbmeter`, read: inaccessible) | missing (see missing.md) |
| RAPL in Action: Experiences in Using RAPL for Power Measurements | 10.1145/3177754 | seeds, earlier reviews, citation graph or helpers' searches (card `khan-2018-rapl`, read: inaccessible) | missing (see missing.md) |
| Evaluating Fuzz Testing | 10.1145/3243734.3243804 | seeds, earlier reviews, citation graph or helpers' searches (card `klees-2018-fuzzing`, read: partial) | accepted |
| Deterministic Parallel High-Quality Hypergraph Partitioning | 10.1137/1.9781611979084.17 (Crossref also returns 10.1137/1.9781611978759.17 with the same metadata) | seeds, earlier reviews, citation graph or helpers' searches (card `krause-2025-detjet`, read: partial) | accepted |
| Software microbenchmarking in the cloud. How bad is it really? | 10.1007/s10664-019-09681-1 | seeds, earlier reviews, citation graph or helpers' searches (card `laaber-2019-microbenchmarking`, read: full, round 2) | accepted |
| SoK: Taxonomy of Attacks on Open-Source Software Supply Chains | 10.1109/SP46215.2023.10179304 | seeds, earlier reviews, citation graph or helpers' searches (card `ladisa-2023-supply-chain`, read: partial) | accepted |
| Reproducible Builds: Increasing the Integrity of Software Supply Chains | 10.1109/MS.2021.3073045 | seeds, earlier reviews, citation graph or helpers' searches (card `lamb-2022-reproducible`, read: full) | accepted |
| Chipmunk: Investigating Crash-Consistency in Persistent-Memory File Systems | 10.1145/3552326.3567498 | seeds, earlier reviews, citation graph or helpers' searches (card `leblanc-2023-chipmunk`, read: partial) | accepted |
| Random numbers for parallel computers: Requirements and methods, with emphasis on GPUs | 10.1016/j.matcom.2016.05.005 | seeds, earlier reviews, citation graph or helpers' searches (card `lecuyer-2017-parallelrng`, read: full, owner download 2026-11-30) | accepted: confirms the key schema |
| Towards Cost-Optimal Query Processing in the Cloud | 10.14778/3461535.3461549 | seeds, earlier reviews, citation graph or helpers' searches (card `leis-2021-costoptimal`, read: full) | accepted |
| PerfFuzz: Automatically Generating Pathological Inputs | 10.1145/3213846.3213874 | seeds, earlier reviews, citation graph or helpers' searches (card `lemieux-2018-perffuzz`, read: partial) | accepted |
| PLATYPUS: Software-based Power Side-Channel Attacks on x86 | 10.1109/SP40001.2021.00063 | seeds, earlier reviews, citation graph or helpers' searches (card `lipp-2021-platypus`, read: partial) | accepted |
| Targeted Property-Based Testing | 10.1145/3092703.3092711 | seeds, earlier reviews, citation graph or helpers' searches (card `loscher-2017-targeted`, read: full) | accepted |
| Test-Case Reduction via Test-Case Generation: Insights from the Hypothesis Reducer | 10.4230/LIPIcs.ECOOP.2020.13 | seeds, earlier reviews, citation graph or helpers' searches (card `maciver-2020-hypothesis`, read: partial) | accepted |
| Finding Logic Bugs in Graph-processing Systems via Graph-cutting (GSlicer) | 10.1145/3725300 | seeds, earlier reviews, citation graph or helpers' searches (card `mang-2025-graph-cutting`, read: full, owner download 2026-11-30) | accepted |
| Taming performance variability | s2:8656f70fa157ff0801b0160783ec932c62a78d06 (DBLP conf/osdi/MaricqDJMSRK18) | seeds, earlier reviews, citation graph or helpers' searches (card `maricq-2018-variability`, read: partial) | accepted |
| Certifying Algorithms | 10.1016/j.cosrev.2010.09.009 | seeds, earlier reviews, citation graph or helpers' searches (card `mcconnell-2011-certifying`, read: partial) | accepted |
| Differential Testing for Software | s2:fc881e8d0432ea8e4dd5fda4979243cac5e4b9e3 (DBLP journals/dtj/McKeeman98; not in Crossref) | seeds, earlier reviews, citation graph or helpers' searches (card `mckeeman-1998-differential`, read: full) | accepted |
| Scalability! But at what COST? | s2:d133ef683d10af9102dad8a2a974b388fa42526a (DBLP conf/hotos/McSherryIM15) | seeds, earlier reviews, citation graph or helpers' searches (card `mcsherry-2015-cost`, read: full) | accepted |
| SoK: The Faults in our Graph Benchmarks | arXiv:2404.00766 | seeds, earlier reviews, citation graph or helpers' searches (card `mehrotra-2024-sok`, read: partial) | accepted |
| Revisiting Graph Analytics Benchmark | 10.1145/3725345 | seeds, earlier reviews, citation graph or helpers' searches (card `meng-2025-revisiting`, read: partial) | accepted |
| Finding Crash-Consistency Bugs with Bounded Black-Box Crash Testing | arXiv:1810.02904 | seeds, earlier reviews, citation graph or helpers' searches (card `mohan-2018-crashmonkey`, read: partial) | accepted |
| Reproducible Floating-Point Aggregation in RDBMSs | 10.1109/ICDE.2018.00098 | seeds, earlier reviews, citation graph or helpers' searches (card `muller-2018-aggregation`, read: full) | accepted |
| Producing wrong data without doing anything obviously wrong! | 10.1145/1508244.1508275 | seeds, earlier reviews, citation graph or helpers' searches (card `mytkowicz-2009-wrongdata`, read: partial) | accepted |
| Fast exact summation using small and large superaccumulators | arXiv:1505.05571 | seeds, earlier reviews, citation graph or helpers' searches (card `neal-2015-superaccumulators`, read: full) | accepted |
| Deterministic Galois: On-demand, Portable and Parameterless | 10.1145/2541940.2541964 | seeds, earlier reviews, citation graph or helpers' searches (card `nguyen-2014-dig`, read: full) | accepted |
| Backstabber's Knife Collection: A Review of Open Source Software Supply Chain Attacks | 10.1007/978-3-030-52683-2_2 | seeds, earlier reviews, citation graph or helpers' searches (card `ohm-2020-backstabber`, read: partial) | accepted |
| Methodological principles for reproducible performance evaluation in cloud computing | 10.1109/TSE.2019.2927908 | seeds, earlier reviews, citation graph or helpers' searches (card `papadopoulos-2019-principles`, read: partial) | accepted |
| Starling: A Scalable Query Engine on Cloud Functions | 10.1145/3318464.3380609 | seeds, earlier reviews, citation graph or helpers' searches (card `perron-2020-starling`, read: partial) | accepted |
| Practical Mutation Testing at Scale: A View from Google | 10.1109/TSE.2021.3107634 | seeds, earlier reviews, citation graph or helpers' searches (card `petrovic-2022-mutation`, read: partial) | accepted |
| SlowFuzz: Automated Domain-Independent Detection of Algorithmic Complexity Vulnerabilities | 10.1145/3133956.3134073 | seeds, earlier reviews, citation graph or helpers' searches (card `petsios-2017-slowfuzz`, read: full, round 2) | accepted |
| All File Systems Are Not Created Equal: On the Complexity of Crafting Crash-Consistent Applications | s2:69879ca2ae33e5e10855f48ab0fa6c4e17ca3770 (DBLP conf/osdi/PillaiCAAAA14) | seeds, earlier reviews, citation graph or helpers' searches (card `pillai-2014-alice`, read: partial) | accepted |
| Fair benchmarking considered difficult: common pitfalls in database performance testing | 10.1145/3209950.3209955 | seeds, earlier reviews, citation graph or helpers' searches (card `raasveldt-2018-fair`, read: full) | accepted |
| Dissecting the software-based measurement of CPU energy consumption: a comparative analysis | arXiv:2401.15985 | seeds, earlier reviews, citation graph or helpers' searches (card `raffin-2024-rapl-software`, read: full, round 2) | accepted |
| Can Applications Recover from fsync Failures? | s2:2423d3b6040c5425c19e92ee58ac1b676c0f6ba9 | seeds, earlier reviews, citation graph or helpers' searches (card `rebello-2020-fsync`, read: partial) | accepted |
| Detecting Optimization Bugs in Database Engines via Non-Optimizing Reference Engine Construction | 10.1145/3368089.3409710 | seeds, earlier reviews, citation graph or helpers' searches (card `rigger-2020-norec`, read: partial) | accepted |
| Testing Database Engines via Pivoted Query Synthesis | arXiv:2001.04174 | seeds, earlier reviews, citation graph or helpers' searches (card `rigger-2020-pqs`, read: abstract) | accepted |
| Finding Bugs in Database Systems via Query Partitioning | 10.1145/3428279 | seeds, earlier reviews, citation graph or helpers' searches (card `rigger-2020-tlp`, read: partial) | accepted |
| Intramorphic Testing: A New Approach to the Test Oracle Problem | 10.1145/3563835.3567662 | seeds, earlier reviews, citation graph or helpers' searches (card `rigger-2022-intramorphic`, read: partial) | accepted |
| Parallel random numbers: as easy as 1, 2, 3 | 10.1145/2063384.2063405 | seeds, earlier reviews, citation graph or helpers' searches (card `salmon-2011-philox`, read: full) | accepted |
| Security Applications of Formal Language Theory | 10.1109/JSYST.2012.2222000 | seeds, earlier reviews, citation graph or helpers' searches (card `sassaman-2013-langsec`, read: partial) | accepted |
| Energy Efficiency Aspects of the AMD Zen 2 Architecture | 10.1109/Cluster48925.2021.00087 | seeds, earlier reviews, citation graph or helpers' searches (card `schone-2021-zen2`, read: partial) | accepted |
| A Survey on Metamorphic Testing | 10.1109/TSE.2016.2532875 | seeds, earlier reviews, citation graph or helpers' searches (card `segura-2016-survey`, read: partial) | accepted |
| Impacts of floating-point non-associativity on reproducibility for HPC and deep learning applications | 10.1109/SCW63240.2024.00028 | seeds, earlier reviews, citation graph or helpers' searches (card `shanmugavelu-2024-nonassociativity`, read: full) | accepted |
| Phase-concurrent hash tables for determinism | 10.1145/2612669.2612687 | seeds, earlier reviews, citation graph or helpers' searches (card `shun-2014-phaseconcurrent`, read: full) | accepted |
| SQLancer (automated testing of database systems), source tree | github:sqlancer/sqlancer | seeds, earlier reviews, citation graph or helpers' searches (card `sqlancer-2026`, read: code) | accepted |
| Fast splittable pseudorandom number generators | 10.1145/2660193.2660195 | seeds, earlier reviews, citation graph or helpers' searches (card `steele-2014-splitmix`, read: full) | accepted |
| Bit-Reproducible Phylogenetic Tree Inference under Varying Core-Counts via Reproducible Parallel Reduction Operators | 10.1101/2025.06.02.656320 | seeds, earlier reviews, citation graph or helpers' searches (card `stelz-2025-bitrepro`, read: partial) | accepted |
| Choosing A Cloud DBMS: Architectures and Tradeoffs | 10.14778/3352063.3352133 | seeds, earlier reviews, citation graph or helpers' searches (card `tan-2019-clouddbms`, read: partial) | accepted |
| Towards effective assessment of steady state performance in Java software: are we there yet? | 10.1007/s10664-022-10247-x | seeds, earlier reviews, citation graph or helpers' searches (card `traini-2023-steadystate`, read: partial) | accepted |
| MLPerf Power: Benchmarking the Energy Efficiency of Machine Learning Systems from µWatts to MWatts for Sustainable AI | arXiv:2410.12032 | seeds, earlier reviews, citation graph or helpers' searches (card `tschand-2025-mlperf-power`, read: partial) | accepted |
| Is Big Data Performance Reproducible in Modern Cloud Networks? | arXiv:1912.09256 | seeds, earlier reviews, citation graph or helpers' searches (card `uta-2020-reproducible`, read: partial) | accepted |
| Benchmarking crimes: an emerging threat in systems security | arXiv:1801.02381 | seeds, earlier reviews, citation graph or helpers' searches (card `vanderkouwe-2018-crimes`, read: full, round 2) | accepted |
| Bitwise Reproducibility as an Incomplete Correctness Signal: A Structural Audit for Parallel Spectral GCMs | 10.31223/X5FF5T | seeds, earlier reviews, citation graph or helpers' searches (card `vokhmintsev-2026-bitwise`, read: abstract) | accepted as a negative-view check; rejected as evidence (weak source) |
| Singularity: Pattern Fuzzing for Worst Case Complexity | 10.1145/3236024.3236039 | seeds, earlier reviews, citation graph or helpers' searches (card `wei-2018-singularity`, read: full, round 2) | accepted |
| MemLock: Memory Usage Guided Fuzzing | 10.1145/3377811.3380396 | seeds, earlier reviews, citation graph or helpers' searches (card `wen-2020-memlock`, read: partial) | accepted |
| Revealing Floating-Point Accumulation Orders in Software/Hardware Implementations | s2:63a8bad61a68430527444f9b38aa60376bd44b88 (DBLP conf/usenix/XieGWX25; arXiv 2411.00442) | seeds, earlier reviews, citation graph or helpers' searches (card `xie-2025-fprev`, read: full) | accepted |
| Memory-Safety Challenge Considered Solved? An In-Depth Study with All Rust CVEs | 10.1145/3466642 | seeds, earlier reviews, citation graph or helpers' searches (card `xu-2021-rust-cves`, read: partial) | accepted |
| GraphFuzz: Automated Testing of Graph Algorithm Implementations with Differential Fuzzing and Lightweight Feedback | arXiv:2502.15160 | seeds, earlier reviews, citation graph or helpers' searches (card `yan-2025-graphfuzz`, read: full) | accepted |
| Do Coverage and Mutation Scores of LLM-Generated Test Suites Correlate with Their Effectiveness? (Replicability Study) | 10.1145/3832093 | seeds, earlier reviews, citation graph or helpers' searches (card `zhao-2026-replication`, read: partial) | accepted |
| Understanding the Robustness of SSDs under Power Fault | s2:7c2b7448c867d3db2edebb2280eb3977bb2d67f8 (DBLP conf/fast/ZhengTQL13) | seeds, earlier reviews, citation graph or helpers' searches (card `zheng-2013-ssd`, read: partial) | accepted |
| A Closer Look at the Security Risks in the Rust Ecosystem | 10.1145/3624738 | seeds, earlier reviews, citation graph or helpers' searches (card `zheng-2023-rust`, read: partial) | accepted |
| FoundationDB: A Distributed Unbundled Transactional Key Value Store | 10.1145/3448016.3457559 | seeds, earlier reviews, citation graph or helpers' searches (card `zhou-2021-foundationdb`, read: partial) | accepted |
| Testing Graph Database Systems via Graph-Aware Metamorphic Relations (Gamera) | 10.14778/3636218.3636236 | seeds, earlier reviews, citation graph or helpers' searches (card `zhuang-2023-gamera`, read: full) | accepted |
| Auditing Rust Crates Effectively | arXiv:2602.06466 | seeds, earlier reviews, citation graph or helpers' searches (card `zoghbi-2026-cargo-scan`, read: partial) | accepted |
| Deterministic parallel random-number generation for dynamic-multithreading platforms (DotMix) | 10.1145/2145816.2145841 | s2-numerics (fwd of Salmon 2011) | pending: pedigree-keyed RNG; our key schema already names draws by entity, low priority |
| BiPart: a parallel and deterministic hypergraph partitioner | 10.1145/3437801.3441611 | s2-numerics | pending: a second deterministic-partitioning cost point beside DetJet |
| High-Precision Anchored Accumulators for Reproducible Floating-Point Summation | 10.1109/ARITH.2017.20 | s2-numerics | pending: alternative exact accumulator; ExactSum already exact |
| Multi-level parallel multi-layer block reproducible summation algorithm | 10.1016/j.parco.2023.102996 | s2-numerics | rejected: MPI/HPC summation, no new mechanism for one machine beyond ReproBLAS |
| A Class of Fast and Accurate Summation Algorithms | 10.1137/19M1257780 | s2-numerics | rejected: accuracy, not reproducibility |
| Toward Accurate and Fast Summation | 10.1145/3544488 | s2-numerics | pending: possible faster exact sum for the ExactSum fixed-cost fix |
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
| Metamorphic Coverage | arXiv:2508.16307 | s2-testing | pending (sent to helper B) |
| Property-based testing in Python: empirical insights | 10.1007/s10664-026-10953-w | Crossref pass 2 | pending |
| APOLLO: Automatic Detection and Diagnosis of Performance Regressions in Database Systems | 10.14778/3357377.3357382 | s2-testing (back of CERT) | pending: performance regressions across versions; relates to the m3-12 gate |
| Understanding Query Optimization Bugs in Graph Database Systems | 10.1145/3779212.3790244 | s2-testing | pending: m7 |
| Compiler validation via equivalence modulo inputs | 10.1145/2594291.2594334 | s2-testing | rejected: compilers; the EMI idea is covered by NoREC and relations |
| Testing Database Engines via Query Plan Guidance | arXiv:2312.17510 | s2-testing; Rigger's site | pending |
| Ephyra; LLM-written PBT studies (2026) | arXiv:2611.23282, 2610.34487 | s2-testing | rejected: LLM test generation, no evidence over written properties |
| Reproducibility Report for ACM SIGMOD 2025 Paper: Clementi | 10.1145/3785021.3787982 | Crossref pass 2 | pending: one sample of the reproduction-report family (negative-result check) |
| Citation-graph passes on OpenAlex (2 hops, four seed files) | citegraph/seeds-*.txt | brief | done by the coordinator 2026-11-30 (`/home/tux/graphlab/review-2026-12/citegraph/r7-trust-seeds-*.tsv`); triaged below |
| Semantic Scholar one-hop passes for the security and measurement seeds | citegraph/seeds-{security,measurement}.txt | brief | pending: running when this checkpoint was cut; rate-limited |
| A Study of Undefined Behavior Across Foreign Function Boundaries in Rust Libraries | 10.1109/ICSE55347.2025.00167 | s2-security | rejected: FFI; our core has no FFI except PyO3, whose boundary is generated |
| deepSURF; Targeted fuzzing for unsafe Rust; RPG; FRIES; generics-aware fuzz target generation | arXiv:2506.15648, 2505.02464; 10.1145/3597503.3639102; 10.1145/3650212.3680348; arXiv:2608.08637 | s2-security | pending: automatic fuzz-target generation for unsafe Rust APIs; our unsafe code has hand-written targets already, low priority |
| Annotating and Auditing the Safety Properties of Unsafe Rust | arXiv:2504.21312 | s2-security | pending: may give a checklist format for our `// SAFETY:` comments |
| SoK: A Defense-Oriented Evaluation of Software Supply Chain Security | arXiv:2405.14993 | s2-security | pending: second supply-chain SoK beside Ladisa et al. (anti-echo check) |
| Cargo Sherlock: An SMT-Based Checker for Software Trust Costs | arXiv:2512.12553 | s2-security | pending |
| Counterexamples in Safe Rust | 10.1145/3691621.3694943 | s2-security | pending |
| A Note on Performance Profiles for Benchmarking Software | 10.1145/2950048 | Crossref | missing (see missing.md) |
| How not to lie with statistics (Fleming, Wallace 1986) | 10.1145/5666.5673 | earlier review | missing (see missing.md) |
| Practical Benchmarking Configurations for Reproducible Execution-Time Measurements | 10.1145/3838807 | s2-measurement | pending: machine configuration rules (governor, SMT, pinning) for the harness fingerprint |
| Experimental Evaluation Methodology for the Era of No Steady Performance | 10.1145/3839448 | s2-measurement | pending |
| Taming Performance Variability caused by Client-Side Hardware Configuration | arXiv:2410.11554 | s2-measurement | pending: single-machine variability sources |
| Stop When It Matters: Detectability-Guided Microbenchmarking for Performance Regressions | 10.1145/3832783.3834367 | s2-measurement; citegraph measurement | pending (round 2): ACM PDF only (blocks scripts); adaptive stopping matters only after the paired gate exists; not decision-changing now |
| Predicting unstable software benchmarks; microbenchmark prioritization and reconfiguration (Laaber et al. 2020–2024) | 10.1007/s10664-021-09996-y; 10.1145/3368089.3409683 | s2-measurement | rejected: microbenchmark-suite management in the JVM; our suites are small |
| Performance-optimization benchmarks for coding agents; LLM benchmark papers (2026) | arXiv:2607.01211, 2606.25530, 2607.07619 | s2-measurement | rejected: out of scope |
| Genoa RAPL vs BMC/IPMI dataset | arXiv:2611.22160 | helper E | pending: possible Zen 4 server evidence |
| (2026) study reporting no AMD RAPL validation | arXiv:2604.07345 | helper E (search snippet) | pending |
| Misleading Microbenchmarks on the Java Virtual Machines (Schiavio et al., SAC 2026) | arXiv:2605.23570 | helper D1 | pending: JVM-specific failure study |
| Etna: An Evaluation Platform for Property-Based Testing | arXiv:2603.27002 | s2-testing | pending (not read by helper B) |

## Citation-graph triage (round 2, 2026-11-30)

Source: the coordinator's OpenAlex 2-hop graphs, 400 rows per seed file, in
`/home/tux/graphlab/review-2026-12/citegraph/r7-trust-seeds-{numerics,testing,security,measurement}.tsv`.
Every row was read by title, year and linked seeds; rows already in this queue are not
repeated. "found via" names the seed file. Rows not listed fall in the block rejections at
the end, with their reason.

| title | id | found via | decision |
|---|---|---|---|
| Evaluating Change Point Detection Methods for Software Performance Regression Analysis | arXiv:2610.09023 | citegraph measurement (citer of daly-2020) | accepted, read partial (card `costa-2026-changepoint`): weekly CPD needs ~50 points; changes § 5.1 |
| SoK: Prudent Evaluation Practices for Fuzzing | 10.1109/sp54263.2024.00137 | citegraph testing (citer of klees-2018) | accepted, read partial (card `schloegel-2024-sok-fuzzing`): shapes E7 |
| Reliable benchmarking: requirements and solutions | 10.1007/s10009-017-0469-y | citegraph measurement | accepted, read partial (card `beyer-2019-reliable`): confirms cgroup memory rule; SMT and boost in the fingerprint |
| Fast, good, and repeatable: summations, vectorization, and reproducibility | 10.1177/1094342020938425 | citegraph numerics | rejected: the open OSTI copy is the SC2019 slide deck, not the paper; topic (vectorized compensated sums) does not move ExactSum, which is exact already |
| Enabling Bitwise Reproducibility for the Unstructured Computational Motif | 10.3390/app14020639 | citegraph numerics | pending: irregular (mesh) reductions; would confirm § 2.1, not change it; low priority |
| Bit-reproducible parallel phylogenetic tree inference (Bioinformatics 2026) | 10.1093/bioinformatics/btag044 | citegraph numerics | duplicate of `stelz-2025-bitrepro` (journal version of the preprint read) |
| Algorithm 908: Online Exact Summation of Floating-Point Streams | 10.1145/1824801.1824815 | citegraph numerics | pending: an exact streaming sum; relevant only to the ExactSum fixed-cost fix (E2); ACM only |
| Condense and Distill: Fast Distillation of Large Floating-Point Sums via Condensation | 10.1137/24m1647217 | citegraph numerics | pending: same use as Algorithm 908; read when E2 runs |
| FLiT: Cross-platform floating-point result-consistency tester and workload | 10.1109/iiswc.2017.8167780 | citegraph numerics | pending: compiler-flag consistency testing; our pinned builds and golden vectors cover the case; low |
| Order-Invariant Real Number Summation: Circumventing Accuracy Loss for Multimillion Summands | 10.1109/ipdps.2016.41 | citegraph numerics | rejected: extension of hallberg-2014-integer for accuracy; our fixed-point weights are already integer |
| Accurate sum and dot product; faithful rounding I–II; quad-double; superblock; Kahan-type summation papers (about 60 rows) | various (e.g. 10.1137/030601818) | citegraph numerics | rejected en bloc: accuracy of summation, not reproducibility (Exclusion: accuracy-oriented summation, round 1) |
| Reproducible BLAS, LU, QR, Krylov, Ozaki-scheme and GPU multiple-precision papers (about 40 rows) | various | citegraph numerics | rejected en bloc: dense or iterative linear algebra and GPU (Exclusion) |
| Stochastic rounding, probabilistic error analysis, FP8, tensor cores, LLM inference nondeterminism | various | citegraph numerics | rejected en bloc: low precision and GPU, out of scope |
| Simplifying and isolating failure-inducing input (delta debugging) | 10.1109/32.988498 | citegraph testing | accepted as background, not read: the reducer idea of § 3.3 is covered by maciver-2020-hypothesis |
| Test-case reduction for C compiler bugs (C-Reduce) | 10.1145/2254064.2254104 | citegraph testing | rejected: compiler-specific reducer; same reason as above |
| Testing the accuracy of query optimizers | 10.1145/2304510.2304525 | citegraph testing (back of CERT) | pending: estimate-quality testing, a neighbour of T3; CERT already read in full; low |
| PUPPY: Finding Performance Degradation Bugs in DBMSs via Limited-Optimization Plan Construction | 10.1109/icse55347.2025.00045 | citegraph testing | pending: run-time performance oracle; would matter only if the measured budget sweep (E4b) becomes a test |
| EXPLAIN Yourself! Finding Query Planner Stalls Across DBMSes | arXiv:2608.23402 | citegraph testing | pending: planning-time blow-ups; our planner is closed-form and small; low |
| Finding Performance Issues in Database Systems by Exploiting Dormant Code Paths | arXiv:2605.22992 | citegraph testing | pending: performance oracle for unused optimizations; low |
| Fawkes: Finding Data Durability Bugs in DBMSs via Recovered Data State Verification | 10.1145/3731569.3764841 | citegraph testing | pending: crash-consistency oracle for m2-29; could add a fate to § 4.5; medium |
| Fuzzing Error Handling Code using Context-Sensitive Software Fault Injection | 10.5555/3489212.3489358 | citegraph testing | pending: error-path fault injection beside gunawi-2008-eio; medium |
| STADS: Software Testing as Species Discovery | 10.1145/3210309 | citegraph testing | pending: residual-risk estimates for fuzz campaigns; would refine "what fuzzing can claim"; medium |
| Magma: A Ground-Truth Fuzzing Benchmark | 10.1145/3428334 | citegraph testing | rejected: C targets; our ground truth is the `toy.rs` seeded bugs |
| Testing Graph Database Systems via Equivalent Query Rewriting; Graph-Aware Fuzzing for GDBMS; GDSynth; Testing Graph Databases with Synthesized Queries | 10.1145/3597503.3639200; arXiv:2607.03741; 10.1145/3774748.3787605; 10.1145/3749186 | citegraph testing | pending: m7 queries only (as round 1's graph-DB rows) |
| SQL DBMS logic-bug, transaction, isolation and fuzzing papers (about 120 rows: SQUIRREL, Mozi, Thanos, SRS, EPSC, DBStorm, Griffin, ...) | various | citegraph testing | rejected en bloc: SQL or transaction engines; the oracle ideas that transfer (TLP, NoREC, DQP, CERT) are read |
| General greybox-fuzzing technique papers (AFL++, Angora, QSYM, Driller, VUzzer, ...) | various | citegraph testing | rejected en bloc: fuzzer engineering; we use libFuzzer as is |
| Is unsafe an Achilles' Heel? A Comprehensive Study of Safety Requirements in Unsafe Rust | 10.1145/3597503.3639136 | citegraph security | pending: a checklist of safety requirements for `// SAFETY:` comments; same use as "Annotating and Auditing the Safety Properties of Unsafe Rust" (round 1 row) |
| Don't Panic! Finding Bugs Hidden Behind Rust Runtime Safety Checks | 10.1145/3719027.3765142 | citegraph security | pending: panics as DoS in safe Rust; supports § 4.1 (catch_unwind into an input error); medium |
| Understanding Atomics and Memory Ordering Issues in Real-World Rust Software | 10.1109/issre62328.2024.00061 | citegraph security | pending: our parallel kernels use atomics; TSan runs already; low |
| Dynamic Analysis of Unsafe Rust: Behaviors and Benchmarks; ERASan; LiteRSan; RunaSan | 10.1145/3828523.3857071; 10.1109/sp54263.2024.00258; arXiv:2509.16389; 10.1145/3828523.3857072 | citegraph security | pending: Rust sanitizers as a faster alternative to Miri for the NEON path (E9); low |
| An Empirical Study of Yanked Releases in the Rust Package Registry | 10.1109/tse.2022.3152148 | citegraph security | rejected: `Cargo.lock` with `--locked` already pins versions |
| Rust verification tools (Verus, Aeneas, Prusti, Creusot, Kani-related, RustHorn, Flux, RefinedRust, ...) | various | citegraph security | rejected en bloc: formal verification; not planned and no decision depends on it |
| LLM-based Rust repair, translation and vulnerability detection (about 20 rows) | various | citegraph security | rejected en bloc: LLM tooling, no evidence over current practice |
| Creating a Virtuous Cycle in Performance Testing at MongoDB | 10.1145/3427921.3450234 | citegraph measurement | pending: follow-up of daly-2020; ACM only; costa-2026-changepoint covers the CPD question |
| AdapBench: Adaptive Early-Stopping and Prioritization for Efficient Microbenchmarking in Cloud-based CI/CD | arXiv:2611.01255 | citegraph measurement | pending (PDF stored, not read): adaptive stopping, after the paired gate exists |
| A statistics-based performance testing methodology for cloud applications (PT4Cloud) | 10.1145/3338906.3338912 | citegraph measurement | pending: stopping rule for cloud runs; relevant only to the cloud instance of m8-03 |
| Unit testing performance with Stochastic Performance Logic | 10.1007/s10515-015-0188-0 | citegraph measurement | pending: per-test performance assertions (Bulej et al.); m3-12 alternative; low |
| Investigating the Impact of Isolation on Synchronized Benchmarks; Initial Experiments with Duet Benchmarking | 10.1145/3773274.3774703; 10.1109/mascots.2019.00035 | citegraph measurement | pending: duet follow-ups; bulej-2020-duet read in full |
| The Truth, The Whole Truth, and Nothing But the Truth: A Pragmatic Guide to Assessing Empirical Evaluations | 10.1145/2983574 | citegraph measurement | pending: sins of reasoning in evaluations; would extend § 5.3's methods page; low |
| Survival of the Luckiest: The Impacts of Noisy Evaluation in Agentic Evolution for Systems | 10.1145/3843967.3844680 | citegraph measurement | pending: noise when agents accept performance changes; relevant to how agent-written optimizations are judged; medium |
| JMH, serverless, FaaS and cloud-benchmark papers (about 150 rows) | various | citegraph measurement | rejected en bloc: JVM microbenchmark suites, serverless and cloud platforms (Exclusion) |
| Mann–Whitney 1947, Wilcoxon 1945, Kruskal–Wallis 1952, bootstrap texts | various | citegraph measurement | rejected: statistical classics, used through the cards that apply them |

