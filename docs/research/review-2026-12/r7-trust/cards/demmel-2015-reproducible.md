---
id: demmel-2015-reproducible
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
---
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
