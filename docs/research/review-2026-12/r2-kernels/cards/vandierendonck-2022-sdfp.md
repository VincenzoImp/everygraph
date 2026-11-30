---
id: vandierendonck-2022-sdfp
title: Software-Defined Floating-Point Number Formats and Their Application to Graph Processing
authors: Hans Vandierendonck
year: 2022
venue: ICS 2022, 17 pages
doi: 10.1145/3524059.3532360
record: crossref:10.1145/3524059.3532360
fulltext: owner download (ACM DL), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2022-vandierendonck-sdfp.pdf sha256:68ce650e1f7360dcad96faee76d11e50d578133c84e6573d01c1a1497f99e9cb
code: https://github.com/hvdieren/graptor (not read)
read: full
read_parts: [§1–8, Algs. 1–5, Lemmas 1–5, Tables 1–4, Figs. 1–5; appendix code not read]
retrieved: 2026-11-30
area: r2-kernels
cites: [vandierendonck-2020-graptor, gleich-2015-beyondweb, beamer-2015-gap, shun-2013-ligra]
cited_by: []
---
**Problem and contract.** Store vertex properties in narrow custom formats (sign, w
exponent bits, p mantissa bits, zero flag, extra bias) to cut cache and TLB misses;
compute in FP32/FP64. The result must match the full-precision one within the
application's own tolerance, not bit for bit.

**How it works.** For values in [2^m, 2^M] the top exponent bits are a fixed pattern
(Lemmas 1–2), so compaction is a shift and a mask, expansion a shift, a blend and an
add; rounding by truncation (§3–4). 2–6 one-cycle instructions on top of a gather
(Table 1); AVX-512 ternary logic helps. PageRank: contributions c in a 16-bit format
(0 sign, 6 exponent, 10 mantissa bits; Lemma 3: valid while n ≤ 2^(2^5)·(1−d)/2)
until the residual δ < 10⁻³, then FP32; accumulators y in FP64. Accelerated (delta)
PageRank: FP32 first, a signed 16-bit format later (Lemma 4). SSSP: distances in a
16-bit format sized by diameter and weight range (Lemma 5). MIS: 2-bit states.

**Results, with their conditions.** 2 × Xeon Gold 6130 (32 cores), Graptor, vector
length 8 or 16. Baseline: Graptor with FP64 properties (PR, APR) or 4-byte (SSSP, MIS).
- PR (Table 3): +20–40% on most graphs (twitter 47.5%, friendster 30.7%, USAroad 88.5%,
  clueweb 14.8%), narrow format in 22–45% of the iterations; residual ‖x − Px‖₁ < 10⁻⁷
  reached. LLC misses per edge down 1.22–1.61×, instructions per edge up 14–27% (Table 4).
- SSSP +10–35%, but −34% on USAroad, where the longest path is underestimated by
  about 45% (rounding error grows with the diameter). MIS up to +262% (friendster).
- The gain needs vectorized gathers: in scalar code the narrow format sped up only 3 of
  12 graphs (MIS, Fig. 3); speed-up correlates with memory-level parallelism ≥ 1.5.
- 1-bit frontiers: up to +50% for APR on large graphs, up to −7.7% on small ones (Fig. 5).
- GAP's PageRank "fails its own verification step" on twitter, friendster, webcc,
  dimacs, uk-union and clueweb (Table 3, "fail").

**Limits.** No comparison against an FP32 baseline for PR; the narrow phase covers a
minority of iterations at tolerance 10⁻⁷; AVX-512 code; road graphs lose for SSSP.

**Takeaways for Everygraph.**
- **No change for our PageRank.** Our product pull is scalar Rust over f32 or f64 with a
  bit-identical contract. A narrow phase changes the bits, so it would be a new precision
  mode, not a strategy. Its gain was measured over FP64 and needs vectorized gathers. If
  P1 or P3 ever shows our ≫ L3 pull is latency-bound with spare MLP, a 16-bit
  contributions arm could be added; until then, monitor.
- The 2-bit and 1-bit state results support compact per-node state in the frontier and
  peeling layers (`primitives.md` § 2): the cost is a mask, the gain is real on graphs
  whose state exceeds L3.
- When we quote GAP's PageRank as a reference, check that its verifier passed on the
  graph (this paper reports failures on six large graphs).

**Safe claims and do-not-claim.** Safe: "16-bit PageRank contributions in early
iterations gave 20–40% over an FP64 vectorized baseline on 2 × Xeon Gold 6130
(Vandierendonck 2022, Table 3)." Do not claim a gain over FP32 or for scalar code.

**Citation leads.** Grützmacher et al. (16-bit PageRank, Anzt heads); Molahosseini et
al. [56] (half precision PageRank); fixed-point PageRank [61].

**Decision proposed.** monitor.
