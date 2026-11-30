---
id: funke-2019-kagen
title: "Communication-free massively distributed graph generation"
authors: Daniel Funke, Sebastian Lamm, Ulrich Meyer, Manuel Penschuck, Peter Sanders, Christian Schulz, Darren Strash, Moritz von Looz
year: 2019
venue: JPDC 131 (2019); conference version IPDPS 2018 (read as arXiv 1710.07565v3)
doi: 10.1109/IPDPS.2018.00043
arxiv: 1710.07565
record: arXiv:1710.07565
fulltext: https://arxiv.org/abs/1710.07565v3
local: /home/tux/graphlab/papers/r8-scale/2018-kagen-funke.pdf sha256:ca789dfb75ce15f858bef1b472dd28712f0fcb08e8c78e8a8ef59036b5f901a3
code: https://github.com/KarlsruheGraphGeneration/KaGen (not cloned)
read: partial
read_parts: [abstract, §1, §2 preliminaries, §3 (communication-free paradigm, pseudorandomization via hashed seeds per recursion subtree and per chunk), §4 ER and R-MAT discussion]
retrieved: 2026-11-30
area: r8-scale
cites: [chakrabarti-2004-rmat]
cited_by: []
---
**Problem and contract.** Generate huge random graphs (Erdős–Rényi, geometric, Delaunay,
hyperbolic, Barabási–Albert) in parallel with no communication, so that the instance
depends only on the seed and the parameters.

**How it works.** Divide and conquer over the id space. Each recursion subtree, or each
chunk, gets its own seed computed from the global seed and the subtree or chunk id, then
hashed to initialize a PRNG (§3). Processing elements that need the same random variates
recompute them consistently. The output is independent of the processor count.

**Results.** Near-linear scaling to thousands of cores (abstract); numbers not re-checked.

**Limits.** The 2018 paper's models do not include Kronecker/R-MAT as its main subject;
the R-MAT reference is the Graph500 code. The KaGen repository adds more models (not
checked).

**Takeaways for Everygraph.** *The seeding rule we need for a > 2^32 test graph:* seed per
chunk of the id space, from (global seed, chunk id), with our counter-based RNG
(m2-27-counter-rng). Then a SCALE-33 graph can be produced in parallel, streamed straight
into ingest, and regenerated bit-identically for any thread count — no 2 TB edge list on
disk. Where: m9-07 (graph generation task) and the oracle's generators. Cost: a Kronecker
edge sampler per chunk (small). Test: generate SCALE 20 with 1 and 16 threads and compare
digests.

**Safe claims and do-not-claim.** Safe: "KaGen derives a seed per recursion subtree so the
instance does not depend on the processor count (Funke et al., §3)". Do not claim KaGen
implements Graph500 Kronecker exactly.

**Citation leads.** Sanders et al. on communication-free generation; TrillionG; the Graph500
reference generator; Penschuck et al. "Recent advances in scalable network generation"
(2020 survey).

**Decision proposed.** adopt (seed-per-chunk generation for m9-07's synthetic graph).
