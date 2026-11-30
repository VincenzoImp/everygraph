---
id: brisebarre-2025-correctrounding
title: Correctly Rounded Evaluation of a Function: Why, How, and at What Cost?
authors: Nicolas Brisebarre, Guillaume Hanrot, Jean-Michel Muller, Paul Zimmermann
year: 2025
venue: ACM Computing Surveys 58(1), 1–34 (article 27 per the author page)
doi: 10.1145/3747840
record: openalex:W4392090332 (OA status hybrid; HAL hal-04474530)
fulltext: none obtained
local: none
read: inaccessible
read_parts: [author-page abstract snippet only]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Access.** Each URL tried once, politely:
- https://dl.acm.org/doi/pdf/10.1145/3747840 → HTTP 403 (ACM blocks scripts)
- https://hal.science/hal-04474530/document → "Making sure you're not a bot!" page
- https://inria.hal.science/hal-04474530 → same anti-bot page
- https://members.loria.fr/PZimmermann/papers/ → lists the paper and links only to HAL
  and the DOI (plus a SageMath script, crsurvey.sage, for its Table 3)
- https://perso.ens-lyon.fr/jean-michel.muller/publications.html → DOI only
- arXiv author search (Zimmermann): no copy.
A person can read it at the HAL or ACM URLs in a browser.

**What the author page says (only text read).** "The goal of this paper is to convince
the reader that a future standard for floating-point arithmetic should" (the snippet is
cut there in the page listing; the rest was not read). Table 3 gives hardness-to-round
upper bounds, reproducible with crsurvey.sage.

**What stands without it (from works read in this area).**
- Different libms return different bits; glibc and the Intel library dispatch by CPU at
  run time; IEEE 754-2019 only recommends correct rounding (gladman-2026-libm §1).
- Correct rounding is now cheap for binary32 and most binary64 functions; glibc and LLVM
  libc ship CORE-MATH code (gladman-2026-libm intro, §3).
- Our pinned pure-Rust `libm` 0.2.16 already contains one CORE-MATH port: `cbrt`
  ("origin: core-math/src/binary64/cbrt/cbrt.c … Ported to Rust in 2025",
  ~/.cargo/registry/…/libm-0.2.16/src/math/cbrt.rs, code read).

**Takeaways for Everygraph (question 5; reasoning, not from this paper).** Correct
rounding buys two things one pinned implementation does not: (a) the same bits as any
other correctly rounded library (glibc's CR functions, LLVM libc, CORE-MATH), so a user
recomputing a layout coordinate or an estimator in NumPy with a CR libm would match; (b)
freedom to upgrade or replace the implementation without changing results. Neither is
needed for the ADR 0014 promise, which is about our own runs. Our result-bearing
transcendentals are few and not compared bit-for-bit with other tools (PageRank, WCC,
Leiden use none; layout and HyperBall do). So "one pinned implementation" is enough
today; CR becomes worth it when the pinned crate must be upgraded (each upgrade is a
`libm` provenance change) and a CR pure-Rust function exists for each function we use.

**Safe claims and do-not-claim.** Nothing may be quoted from this paper. Cite only as a
survey arguing for correct rounding in a future standard (title-level).

**Citation leads.** CORE-MATH (Sibidanov, Zimmermann, Glondu ARITH 2022; slides in
numerics/); LLVM libc math; Anderson et al. 2026 CR vector functions (numerics/).

**Decision proposed.** defer (read when a manual download is available); the decision
on question (5) rests on gladman-2026-libm and the code read.
