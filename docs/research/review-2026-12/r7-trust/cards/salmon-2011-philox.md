---
id: salmon-2011-philox
title: Parallel random numbers: as easy as 1, 2, 3
authors: John K. Salmon, Mark A. Moraes, Ron O. Dror, David E. Shaw
year: 2011
venue: SC '11 (International Conference for High Performance Computing, Networking, Storage and Analysis), 1–12
doi: 10.1145/2063384.2063405
record: openalex:W2075075402
fulltext: local copy (earlier review; D. E. Shaw Research page)
local: /home/tux/graphlab/papers/numerics/2011-salmon-philox.pdf sha256:841f68114b052f436a818680c90d685ce796e492a448a1064e939adefbe596c6
read: full
read_parts: [§1–2 (definitions, period, Crush-resistance), §3 skimmed, §4 (Threefry, Philox, multiplier search), §5 Table 2, §6]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [steele-2014-splitmix, lecuyer-2017-parallelrng]
---
**Problem and contract.** Random numbers for massively parallel machines without per-
stream state or sequence: x_n = b_k(n), a keyed bijection of a counter. Any thread can
compute any draw; results are "machine-independent … even with different levels of
physical parallelism" (§1). Not cryptographic for Philox/Threefry (ARS and AES are
cipher-based).

**How it works.** Philox-N×W-R (§4): a Feistel-like S-P network whose S-box is
hi(a·M) ⊕ k ⊕ L and lo(a·M), with the key bumped by Weyl constants each round.
Multipliers found by searching for avalanche in few rounds (0xD2511F53, 0xCD9E8D57 for
4×32). Four rounds fail avalanche; full Crush-resistance (SmallCrush, Crush, BigCrush,
plus multistream and substream layouts of keys and counters, §2.2) was verified at 7
rounds for Philox4×32; 10 rounds is the recommended version with "safety margin".
Period of a 4×32 counter: 2^130 values per key; 2^64 keys.

**Results, with their conditions.** Table 2 (Xeon X5667 one core, gcc 4.5.3; GTX580;
HD6970; same portable source):
| generator | CPU cpB | NVIDIA GB/s |
|---|---|---|
| Philox4×32-7 | 2.4 | 201.6 |
| Philox4×32-10 | 3.6 | 145.3 |
| Philox4×64-10 | 3.2 | 61.5 |
| Threefry-4×64-20 | 1.9 | 52.8 |
| Mersenne Twister | 2.0 | 18.3 |
| MRG32k3a (MKL, 1000×4 output) | 3.8 | — |
Recommendation (§5): AES-NI if available; otherwise Threefry-4×64-20 on CPUs and
Philox-4×32-10 on GPUs. "No clear winner emerges".

**Limits.** Statistical evidence only (TestU01); no proof. 2011 hardware. cpB is bulk
throughput; one-draw latency is not reported.

**Takeaways for Everygraph.**
1. `everygraph_core::rng::draw` (crates/everygraph-core/src/rng.rs) is Philox4×32-10 with
   key = seed XOR (purpose tag × 0x9E3779B97F4A7C15) and a four-word counter [entity,
   level, round, draw]. This matches the paper's intended use: keys select streams,
   counters address draws; layouts of that kind are the ones tested in §2.2.
2. Speed: 3.6 cpB ≈ 58 cycles per 128-bit block on a 2010 core; our use is one block per
   node per round, so it is not a bottleneck unless a draw is made per edge. On a CPU,
   their own data say Threefry-4×64-20 or Philox4×64-7 would be about 2× faster
   (1.9–2.0 cpB). Philox4×32 was kept for 32-bit multiplies, which are the same on every
   target including wasm32 and i686 (rng.rs header). That reason still holds.
3. Rounds: 7 is the measured minimum; 10 is margin. Dropping to 7 would save ~1/3 of the
   cost but change every draw (a numerics-version bump). Not worth it.
4. A gap the paper does not address: draws of 64-bit entities (edge offsets) use counter
   words 0 and 1; keys of 64 bits leave no room for a level in the key. Our schema puts
   level in the counter or in the purpose: consistent with the paper.

**Safe claims and do-not-claim.** Safe: "Philox4×32-10 passes BigCrush with three rounds
of margin and is counter-based (Salmon et al. 2011)". Do not claim it is the fastest CPU
option (their Table 2 says otherwise) or cryptographically secure.

**Citation leads.** Random123 library; Widynski 2020 Squares (in numerics/); Manssen et
al. 2012 (GPU RNG tests); L'Ecuyer et al. 2017 (lecuyer-2017-parallelrng); Steele et al.
2014 (steele-2014-splitmix); PractRand results for Philox (not found in a paper).

**Decision proposed.** adopt (keep Philox4×32-10); no change.
