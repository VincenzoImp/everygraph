---
id: collange-2015-exblas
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
---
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
