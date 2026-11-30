---
id: brisebarre-2025-correctrounding
title: Correctly Rounded Evaluation of a Function: Why, How, and at What Cost?
authors: Nicolas Brisebarre, Guillaume Hanrot, Jean-Michel Muller, Paul Zimmermann
year: 2025
venue: ACM Computing Surveys 58(1), article 27 (HAL cover sheet: 2026, 58(1))
doi: 10.1145/3747840
record: openalex:W4392090332 (OA status hybrid; HAL hal-04474530)
fulltext: owner download of the HAL copy hal-04474530v4 (CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r7-trust/2025-brisebarre-correctrounding.pdf sha256:b311af59f4a1a0f88b7e00605687f71b92754fbe56ff2314f65ee814adc7897e
read: full
read_parts: [§1–§3, §4.1 and §4.5 in full; §4.2–§4.4 and §5.1 (the table maker's dilemma theory, worst-case searches) read for their conclusions, proofs skimmed; §5.2, §6, §7, conclusion in full; Table 5 checked with pdftotext -layout]
retrieved: 2026-11-30
area: r7-trust
cites: [gladman-2026-libm]
cited_by: []
---
**Problem and contract.** Should a floating-point standard *require* correctly rounded
(CR) elementary functions, and what does it cost? A survey by authors of CRLibm and
CORE-MATH, arguing yes.

**How it works.**
- Why (§3): validation and portability need an unambiguous specification. An error bound
  (say 0.501 ulp) is not enough for reproducibility, defined after Ahrens et al. as bitwise
  identical results across runs and hardware; only one result per (function, rounding,
  format, input) works, and the only defensible one is the correctly rounded value.
- How (§4): Ziv's strategy — a fast approximation with a cheap rounding test, and more
  accurate paths only when the test fails; the table maker's dilemma (how much accuracy
  the hardest inputs need) is solved by worst-case searches: exhaustively in binary32 in
  hours, with lattice methods (BaCSeL) in binary64.
- Cost (§5.2): the fast path needs about p + 10 correct bits so the slow path runs with
  probability around 10⁻³; average latency then matches non-CR libraries. Vector (SIMD)
  versions are harder: one slow lane slows all lanes; "we are not aware of any publications
  … on correctly rounded vector functions". Disabling the rounding test gives a faster,
  non-CR function.
- Limits (§6): binary128 and bivariate functions (pow, atan2, hypot) only near 1 or in
  limited ranges; sin/cos worst cases in binary64 known only for |x| < 2^11; CR can break
  range properties (asin(1) > π/2 in double-extended).

**Results, with their conditions.** Table 5: reciprocal throughput in cycles, binary64,
Xeon Silver 4214 — cos: CORE-MATH 57.6, glibc 2.40 40.4, Intel 15.4, LLVM 32.5; exp: 15.5,
11.6, 9.4, 18.5; log1p: 21.7, 21.8, 17.4, 29.9; pow: 51.4, 38.8, 32.3, 34.1 (LLVM pow not
CR); hypot: 21.4, 29.6, 22.7, 209.9. Non-CR figures are glibc and Intel. "Within a factor
of two of the GNU libc and/or the Intel library" (§7). State in February 2025: CORE-MATH
covers all C23 binary32 and binary64 functions except compound and lgamma; LLVM libc all
binary32 except erfc and 14 binary64 functions; glibc has integrated about 25 CORE-MATH
binary32 functions; glibc removed IBM MathLib's slow path because pow could take up to
440,000 cycles.

**Limits.** An advocacy survey by the library authors; performance from one CPU; no
vector numbers.

**Takeaways for Everygraph** (question 5; ADR 0014). The full read confirms the card's
earlier position and gives it primary sources:
- One pinned implementation is enough for our own bit-identical promise. CR is the only
  way to match *other* libraries bit for bit and to change the implementation without
  changing results (§3.1–3.2).
- The scalar cost is small (Table 5: within 2× of glibc, sometimes faster), so adopting CR
  functions one by one as they reach the pinned pure-Rust `libm` is cheap for scalar code.
- Our hot transcendental loops (layout forces, HyperBall estimators) may be vectorized;
  there CR has no published solution, and a CR function used in a SIMD loop either forces
  scalar code or keeps a branch per lane. Measure before adopting CR in those loops.
- Keep arguments of sin/cos small (|x| < 2^11) in any code whose bits we promise.
- Where: ADR 0014 note; r7 synthesis row "Transcendentals". Cost: none now. Test: an A/B of
  the layout kernel with the pinned `libm` against a CR replacement for its functions.

**Safe claims and do-not-claim.** Safe: "correctly rounded binary64 functions ran within
2× of glibc and the Intel library on one Xeon (Table 5)"; "no correctly rounded vector
functions were published by 2025 (§5.2)". Do not claim CR is free in SIMD code.

**Citation leads.** CORE-MATH (Sibidanov, Zimmermann, Glondu, ARITH 2022); Lim and
Nagarakatte RLIBM (PLDI 2021, POPL 2022); Ahrens, Demmel, Nguyen 2020 (reproducible sums).

**Decision proposed.** adopt as the source for question 5's position (one pinned libm;
CR one function at a time; measure before CR in vector loops).
