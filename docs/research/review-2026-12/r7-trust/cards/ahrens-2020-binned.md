---
id: ahrens-2020-binned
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
---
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
