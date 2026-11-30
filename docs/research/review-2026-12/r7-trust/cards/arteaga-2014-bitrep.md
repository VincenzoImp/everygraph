---
id: arteaga-2014-bitrep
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
---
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
