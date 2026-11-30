---
id: gladman-2026-libm
title: Accuracy of Mathematical Functions in Single, Double, Double Extended, and Quadruple Precision
authors: Brian Gladman, Vincenzo Innocente, John Mather, Katsuhisa Ozaki, Paul Zimmermann
year: 2026
venue: technical report, August 2026 version (living document)
doi: none
record: none fetched (Semantic Scholar rate-limited, OpenAlex daily budget spent); author page members.loria.fr/PZimmermann/papers/accuracy.pdf
fulltext: https://members.loria.fr/PZimmermann/papers/accuracy.pdf
local: /home/tux/graphlab/papers/numerics/2026-gladman-libm-accuracy.pdf sha256:9559545b1a6f445234fb969e7909e50be07f42b00e878d15e4fc2b5264a6a402
read: partial
read_parts: [abstract-quote and intro, §1 (method, run-time dispatch), §2 summary paragraphs, §3 binary64 summary and notes, §4 GNU libc note on Intel vs AMD; per-function tables not re-read (earlier review quotes Table 3)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [brisebarre-2025-correctrounding]
---
**Problem and contract.** Largest known error, in ulps against MPFR, of 13 maths
libraries (GNU libc 2.44, Intel IML, AMD LibM, Newlib, OpenLibm, Musl, Apple, LLVM libc,
MSVC, FreeBSD, ArmPL, CUDA, ROCm) for binary32, binary64, extended and binary128, round to
nearest. Exhaustive for univariate binary32 (upper bounds); search-based elsewhere
(lower bounds).

**How it works.** MPFR reference at higher precision; ulp of the exact result; special
rules for NaN and infinities (§1); a black-box search for the worst inputs where
exhaustive testing is impossible.

**Results, with their conditions.**
- Agreement: IEEE 754-2019 only recommends correct rounding, so "users might get
  different results with different libraries, or different versions of the same
  library" (intro), with cited cases of missed LHC collisions and neuroimaging
  irreproducibility.
- Same library, different hardware (§1): glibc and IML dispatch at run time by CPU
  (FMA, SSE, AVX, AVX2, AVX-512); rsqrt/rcp differ between Intel and AMD, so one binary
  can give different results on two x86-64 machines; glibc extended `expm1l` returned
  different bits on AMD and Intel for the same input (§4 note).
- Progress: for almost all binary32 univariate functions some library is presumably CR
  (§2); in binary64 glibc has ten CR functions and all LLVM libc functions except atan,
  atan2, pow seem CR (§3). CR is reachable "at very low cost" (intro).
- CR integration can regress: glibc 2.44 "yields huge errors for sinh, due to a bug in
  the integration from the CORE-MATH code" (§3).
- From the earlier review (Table 3, binary64): FreeBSD 15.1 `pow` 636 ulp; musl `sin`
  0.831, `cos` 0.834, `atan2` 1.55 ulp.

**Limits.** Lower bounds for binary64; library versions move fast; one rounding mode.

**Takeaways for Everygraph (question 5).**
1. The agreement problem is real between libraries and even between CPUs for one
   library, which is why math.rs pins one pure-Rust `libm` (0.2.16) compiled from one
   source on every target. That removes run-time dispatch and library choice from the
   result. It is enough for ADR 0014 (our runs agree with our runs).
2. Correct rounding would also give agreement with other CR libraries and stability
   across upgrades. The sinh regression shows CR code is not automatically safe to
   adopt: golden vectors (numerics_golden.rs) must stay the guard either way.
3. The pinned crate already ports CORE-MATH `cbrt` (code read). Track which functions
   we call (sin, cos, exp, ln, log2) as they become CR ports; switching each one is a
   `libm` provenance change, so batch them.
4. Avoid `pow` (FreeBSD lineage, 636 ulp): already a rule in math.rs.

**Safe claims and do-not-claim.** Safe: "maths libraries return different results, and
glibc can differ between Intel and AMD CPUs through run-time dispatch (Gladman et al.
2026)". Do not claim our `libm` is correctly rounded, or that its error is known: the
report does not test the Rust `libm` crate.

**Citation leads.** CORE-MATH project (its ref. [35]); Black, Burton, Miller (the
quote in the opening); "Reproducibility of neuroimaging analyses across operating
systems" 2015 (its ref. list; authors not checked); the LHC missed-collisions case (its [7]).

**Decision proposed.** adopt as evidence for R2/R14; monitor CR ports in the pinned crate.
