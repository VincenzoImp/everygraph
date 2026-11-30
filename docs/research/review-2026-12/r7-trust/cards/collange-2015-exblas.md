---
id: collange-2015-exblas
title: Numerical reproducibility for the parallel reduction on multi- and many-core architectures
authors: Sylvain Collange, David Defour, Stef Graillat, Roman Iakymchuk
year: 2015
venue: Parallel Computing 49, 83–97
doi: 10.1016/j.parco.2015.09.001
record: openalex:W1953299766 (green OA at HAL hal-00949355v4 and lirmm-01206348)
fulltext: none read (paper inaccessible to scripts); code and a co-author's secondary description read
local: none for the paper
code: https://github.com/riakymch/exblas @ 856130ebcfe906f519a623d57d1359e744e29042 (licence field "Other"; header "Copyright (c) 2016 Inria and University Pierre and Marie Curie, All rights reserved")
read: code
read_parts: [src/cpu/blas1/superaccumulator.hpp (AccumulateWord, Accumulate), src/cpu/blas1/ExSUM.FPE.hpp (expansion, 2Sum variants), README.md; secondary: Wiesenberger et al., arXiv 1807.01971 v2 §3.1]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [neal-2015-superaccumulators]
---
**Access.** URLs tried, each once: https://hal.science/hal-00949355/document and
https://hal-lirmm.ccsd.cnrs.fr/lirmm-01206348/document → "Making sure you're not a bot!"
page; publisher (doi.org/10.1016/j.parco.2015.09.001) not tried, paywalled per the
earlier review; arXiv: no copy (author search on export.arxiv.org). Secondary source
read: Wiesenberger, Einkemmer, Held, Gutierrez-Milla, Saez, Iakymchuk, "Reproducibility,
accuracy and performance of the Feltor code and library", arXiv 1807.01971v2, stored at
/home/tux/graphlab/papers/r7-trust/2019-wiesenberger-feltor.pdf sha256:772638fecc270e6c90af32a2fdafa9099c4478af52daca258bf630fe6f9aebd6
(bibliographic metadata not fetched).

**Problem and contract (from code and README).** ExSUM, ExDOT, ExGEMV, ExTRSV, ExGEMM:
correctly rounded, reproducible results independent of partitioning, order, thread
scheduling and reduction tree, on CPUs (AVX, TBB), Xeon Phi and GPUs (OpenCL).

**How it works (code).**
- Superaccumulator: vector of int64 words covering exponents −1075..1023 with K = 12
  carry-save bits per word (52 digits per word, so about 41 words); a double is cut into
  52-bit integer pieces with ldexp/rint and added word by word; `AccumulateWord` adds
  with an overflow flag (`xadd`) and propagates carries in a loop; the comment says
  updates may be atomic and "accumulation and carry propagation can happen in any
  order" (superaccumulator.hpp).
- In front of it, a floating-point expansion of N doubles per SIMD lane, updated with
  error-free 2Sum (Knuth, biased SIMD, or FMA-based); only when the expansion cannot
  absorb the error is a term flushed to the superaccumulator (ExSUM.FPE.hpp).

**Results, with their conditions (secondary only).** Wiesenberger et al. §3.1: the long
accumulator "is so rarely invoked that only little overhead (less than 8%) results on
summing large vectors"; for "very small summations" (vector updates y ← αx + βy) FPEs or
long accumulators "introduce too much overhead to be practical", so they fix the order
of operations instead. No machine or table given for the 8% in the part read.

**Limits.** The paper itself is unread: no figures, machines or speedups can be quoted
from it. Licence of the code is unclear (all rights reserved header): read only, do not
copy.

**Takeaways for Everygraph.**
1. The hybrid (cheap float expansion first, exact integer accumulator as backstop) is the
   way to get exactness near float speed for long sums. Our `ExactSum` add is already a
   few integer ops; an FPE front would matter only if a profile shows `ExactSum::add` as
   a hot spot (see neal-2015-superaccumulators, takeaway 2).
2. Their split matches ours: long global sums exact; short per-element sums in a fixed
   order (Feltor §3.1). Good precedent for the ADR 0014 per-node/global rule.

**Safe claims and do-not-claim.** Safe (with the secondary source named): "ExBLAS
combines floating-point expansions with a long accumulator; its authors report < 8%
overhead on large sums". Do not quote any number as from Collange et al. 2015.

**Citation leads.** Collange et al. 2015a "Full-speed deterministic bit-accurate parallel
FP summation" (HAL); Iakymchuk et al. reproducible CG (arXiv 2005.07282); Chohra et al.
2015; Wiesenberger et al. 2019 (Feltor).

**Decision proposed.** defer (re-read the paper when a browser download is possible);
nothing to build.
