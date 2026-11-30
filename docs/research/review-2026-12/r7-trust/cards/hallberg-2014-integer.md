---
id: hallberg-2014-integer
title: An order-invariant real-to-integer conversion sum
authors: Robert Hallberg, Alistair Adcroft
year: 2014
venue: Parallel Computing 40(5-6), 140–143
doi: 10.1016/j.parco.2014.04.007
record: openalex:W2083835126
fulltext: adcroft.github.io (author copy, per earlier review)
local: /home/tux/graphlab/papers/numerics/2014-hallberg-order-invariant-integer-sum.pdf sha256:fec3cc02fcd6b9eece1ac23690b54fe8ca40e78afc72b34bc16365698125ee9a
read: full
read_parts: [§1–3, Tables 1–3]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Problem and contract.** Global sums in an ocean/climate model that do not depend on
the processor count or the domain decomposition. Each real is converted to N signed
64-bit integers of M useful bits each (fixed point); integer sums are exact in any order;
the result is converted back once. Values below the grid lose precision at conversion;
there is no other error.

**How it works.** r = Σ_i a_i·2^((i − N/2)·M), M < 63 (eq. 1). Conversion: for i from N−1
down, a_i = (long)(r·2^-(…)), r −= a_i·2^(…): 2N real multiplies and N real subtractions,
then N integer adds (§2). Each a_i stays below 2^M, so 2^(63−M) − 1 values can be added
before any carry; carry is done once at the end, then the representation is made
canonical (all a_i of one sign) before conversion back, or the rounding would differ.
Table 1: M = 46 allows 131,071 summands without carry. N = 6, M = 46 covers more than the
binary32 range; N = 2 suffices if the magnitude is known in advance (§2).

**Results, with their conditions.** Table 3: Cray XT6, global sums of a 360×180 array
of doubles, 24,000 times, MPI, 5 trials:
| | 72 cores | 648 cores |
|---|---|---|
| direct sum | 0.98 s | 2.22 s |
| integer sum N = 3 | 10.4 s (10.5×) | 5.0 s (2.2×) |
| integer sum N = 6 | 21.1 s (21×) | 8.1 s (3.5×) |
| gather to one rank | 3,247 s | ~1.8·10^6 s (extrapolated) |
Model: "between 2N and 4N times" a float sum when compute bound, much less when memory or
communication bound (§3). In the GOLD ocean model, conservation of water and salt could
be checked to 1 part in 10^18, up to 3 orders of magnitude better than with float sums.

**Limits.** Short paper; one test array; the range and precision must be chosen per
application; no overflow detection is described beyond the carry-bit budget. The cost
ratios are for a small array (64,800 values per sum), where the conversion dominates.

**Takeaways for Everygraph.**
1. This is exactly the mechanism of our schedule-dependent sums: Leiden's fixed-point
   i64 weights and gains (N = 1; crates/everygraph-community/src/weights.rs, level.rs
   GAIN_SCALE = 2^-50). With N = 1 and the scale chosen once from the exact total, the
   cost is one multiply and round per weight at load, then one integer add or atomic
   add per update: the cheapest order-free mechanism known. Keep it (sota-numerics R5).
2. Their 2N–4N factor is the conversion cost; we pay it once per edge at level 0, not
   per update. So the per-update cost equals an integer add, which is cheaper than an
   f64 CAS loop on x86 (inference; no atomic float add on x86).
3. The canonical-form step before conversion back (§2) applies to any multi-limb
   variant (sota-numerics option D, i128 or two limbs): carry and normalize sign before
   `as f64`, or two equal sums can round differently. Add a test if option D is built.
4. Their "conservation to 1e-18" use maps to our "parent total = sum of children" check
   at every map level: compare integer totals, not floats.

**Safe claims and do-not-claim.** Safe: "integer (fixed-point) sums are exact in any
order and are used in production climate models (Hallberg and Adcroft 2014)". Do not
quote 10.5× as a general cost: it is a 64,800-element MPI sum on 72 cores.

**Citation leads.** Robey et al. 2011 Parallel Computing ("In search of numerical
consistency"); He and Ding 2001 (double-double sums); Villa et al. CUG 2009; MOM6
`mpp_reproducing_sum` implementation (GFDL, code not read).

**Decision proposed.** adopt (already adopted for Leiden weights; extend R5 wording to
cite it as prior art and to require the canonical-form step for multi-limb sums).
