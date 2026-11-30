---
id: steele-2014-splitmix
title: Fast splittable pseudorandom number generators
authors: Guy L. Steele Jr., Doug Lea, Christine H. Flood
year: 2014
venue: OOPSLA 2014 (SPLASH '14), Proceedings, 453–472
doi: 10.1145/2660193.2660195
record: openalex:W2011998344
fulltext: https://gee.cs.oswego.edu/dl/papers/oopsla14.pdf (Doug Lea's page)
local: /home/tux/graphlab/papers/r7-trust/2014-steele-splitmix.pdf sha256:b649fa7c2462ef14ac4647d1b50481400ea622fe58e23fae7a0651d36338bdc1
read: full
read_parts: [§1–8, Fig. 11–18 (code), Tables 1–3, Fig. 19–20]
retrieved: 2026-11-30
area: r7-trust
cites: [salmon-2011-philox]
cited_by: []
---
**Problem and contract.** A fast PRNG object with a split() that returns a second,
"seemingly independent" generator without locks, for fork-join programs; reproducible
from a seed even in parallel (§1). Not for security: two outputs reveal the state (§8).
Became java.util.SplittableRandom in JDK 8.

**How it works.** State = (seed, γ), γ odd. next: seed += γ; output mix64(seed), where
mix64 is the MurmurHash3 finalizer (shifts 33, multipliers 0xff51afd7ed558ccd,
0xc4ceb9fe1a85ec53; Fig. 16). split: the new object gets seed' = mix64(next seed) and
γ' = mixGamma(next seed); mixGamma uses Stafford's "variant 13" mixer (0xbf58476d1ce4e5b9,
0x94d049bb133111eb), forces γ odd, and flips γ values with too few 01/10 bit pairs (§3).
Derivation from Leiserson–Schardl–Sukha DotMix by program transformation (§2). Each
γ gives a Weyl sequence of period 2^64; "almost 2^63" γ values (§8). jump(n) is seed +=
γ·n, so the generator is counter-based in form: output n = mix64(seed0 + n·γ).
About 9 64-bit ops per 64-bit output (abstract).

**Results, with their conditions.**
- Quality (Table 1): 16 γ values, sequential use: DieHarder 3.31.1, 7 runs × 110 tests
  (770): 11–19 "weak", 0–1 "failed"; TestU01 BigCrush, 3 runs × 160 (480): 0–3 suspect,
  0 clear failures. Mersenne Twister: 15 weak, 0 failed. Split patterns (Table 2,
  balanced trees of 2–256 generators, chained splits): BigCrush 0 failures.
  java.util.Random: 19 BigCrush failures on all three runs.
- Speed (Table 3, AMD 6278 and Intel X7560, JDK 8, median of 5): SR8 nextLong 247–274 M/s,
  1.55–8.29× java.util.Random and ThreadLocalRandom except nextInt (0.82–0.86×).
  Parallel streams scale about linearly: ~17× (AMD) and ~22× (Intel) at 32 threads.
Not tested: keyed or multi-dimensional counters; PractRand; correlations between
streams with nearby seeds and equal γ.

**Limits.** Authors' own (§8): γ choices and the suppression of "bad" γ rest on intuition
("engineering superstition"); more testing is needed. Seen here: two generators with the
same γ and seeds that differ by a multiple of γ produce the same sequence shifted (the
paper notes duplicate streams when seed and γ collide, §3); the quality evidence is for
sequences and split trees, not for a hash of structured counters.

**Takeaways for Everygraph.**
1. Question (4): SplitMix would be 4–6× cheaper per bit than Philox4×32-10 (9 ops per
   64 bits vs 10 rounds of 2 multiplies plus xors per 128 bits; inference from op
   counts, not measured). But our draws are keyed by (seed, purpose) and addressed by a
   four-word counter. Mapping that onto seed + n·γ needs a packing of entity, level,
   round and draw into one 64-bit n, and different keys would be offsets of one Weyl
   sequence: overlap is possible by construction. Philox mixes the key into every round
   and was tested for key/counter layouts (salmon-2011-philox §2.2). Keep Philox for
   results (rng.rs, R9).
2. SplitMix-style mixers are fine where no promise rests on independence: the code uses
   the variant-13 finalizer as a keyed hash in egmap/verify.rs l. 375–381 and as a test
   stream in everygraph-memtest and pq_bench. Leave them; do not let them reach results.
3. If a per-edge draw ever becomes hot (sampling), measure Philox4×32-7 or Philox4×64
   before any non-counter design; changing generator changes every result (provenance
   `numerics` bump).

**Safe claims and do-not-claim.** Safe: "SplitMix passes BigCrush in sequential and
split use and costs about 9 ops per 64 bits (Steele et al. 2014)". Do not claim
SplitMix streams are independent for arbitrary seeds, or that it is a counter-based
generator in the sense of Salmon et al.

**Citation leads.** Claessen and Pałka 2013 (splittable PRNG via crypto hash); Leiserson,
Schardl, Sukha 2012 (DotMix, pedigrees); Schaathun 2015 on splittable PRNG quality
(title and venue not verified); O'Neill PCG report; Vigna on SplitMix64/xoshiro.

**Decision proposed.** reject for result-bearing draws; monitor (no change to the
existing non-result uses).
