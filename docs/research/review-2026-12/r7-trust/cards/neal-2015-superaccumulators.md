---
id: neal-2015-superaccumulators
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
---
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
