---
id: wei-2018-singularity
title: "Singularity: Pattern Fuzzing for Worst Case Complexity"
authors: Jiayi Wei, Jia Chen, Yu Feng, Kostas Ferles, Isil Dillig
year: 2018
venue: ESEC/FSE 2018
doi: 10.1145/3236024.3236039
record: crossref:10.1145/3236024.3236039
fulltext: author copy taken by the earlier review (papers/testing)
local: /home/tux/graphlab/papers/testing/2018-wei-singularity.pdf sha256:a548a6de0fc48ead09940b0c3958d1891c17d2975be33e1a8f67ce3284258331
read: full
read_parts: [all sections: §1–3 (problem, RCG), §4 (pattern optimization), §5 (GP algorithm, fitness, Algorithm 1), §6 implementation (resource measured by instruction counts), §7.1–7.5, §8; related work skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [petsios-2017-slowfuzz]
cited_by: []
---
**Problem and contract.** Find inputs that drive a program to its worst-case running
time, and the *pattern* that scales them, so that the bad case can be built at any size.
Cost = instruction count (deterministic), not wall time.

**How it works.** Inputs are not mutated bytes but small programs, "recurrent computation
graphs" (RCGs, §3): an initial state, update functions applied n times, an output map.
Components come from a typed DSL per input kind; for graphs (Table 4): `emptyGraph`,
`addN`, `addE`, `growE`, `growLoop`, `bridgeE`, `deleteE`, `mergeGraph`, `updateEValue`,
`addCompleteN`. Genetic programming evolves RCGs; fitness is cost at one size n̂ (250
in §7.1); restart after 150 generations without gain. A pattern is accepted if cost fits
the expected worst-case curve with R² > 0.95.

**Results, with their conditions.** §7.1, 3 h per algorithm: worst case reached in 16 of
17 textbook algorithms; Hopcroft–Karp missed (found O(V+E), expected O(E√V)). Table 3
(STAC): 8 of 10 attack vectors; textCrunchr failed because fitness was measured at 1 KB
against a 400 KB budget; airplan3 failed because one evaluation took > 3 min. §7.5: five
confirmed performance bugs, including JGraphT push–relabel max-flow at O(n^5) against an
expected O(n^3), and quadratic `copyOf` in Guava via hash collisions.

**Limits.** Java only; patterns limited by the component library (its own Hopcroft–Karp
failure); fitness at one small size misses size-threshold effects (textCrunchr). The
complexity fit is empirical.

**Takeaways for Everygraph.**
1. Hang rule for readers and kernels: **the oracle for "hangs" is a deterministic work
   counter, not a timeout** (Singularity and SlowFuzz both count instructions). Our fuzz
   runs set no `-timeout`, so libFuzzer's default (1200 s per input) is the only hang
   oracle (`tools/fuzz.sh` l. 23–31). Cheapest test: a per-target work budget (bytes
   decoded, rows emitted, loop iterations) asserted ≤ c × input length, plus
   `-timeout=10` as a backstop. arrow-rs #12495 (2026-11-29: `skip_records` spins forever
   on a page with fewer repetition levels than declared; a byte-flip fuzz hung 6 times in
   36,000 mutations) shows hangs are real in the Parquet path we will wrap.
2. Graph-shaped generators (Table 4) are a ready component list for m3-10's memory
   search and for hostile-but-decodable adjacency (Challenge 6). Sizes must straddle our
   thresholds (spill, 2^16 chunk) — the textCrunchr lesson.
3. Fitting cost against size at three small sizes predicts large-n blow-ups; applied to
   untracked heap this is Challenge 3.1 (not new here; still not built).
Licence: paper only; Singularity code not read.

**Safe claims and do-not-claim.** Safe: "pattern-based search found worst cases in 16 of
17 algorithms in 3 h each, and an O(n^5) max-flow in JGraphT". Do not claim it finds all
worst cases or that our kernels have none.

**Citation leads.** Wise (Burnim et al. ICSE 2009); Badger (Noller et al. ISSTA 2018);
HotFuzz (Blair et al. NDSS 2020); PerfFuzz; Travioli.

**Decision proposed.** adopt the work-counter hang oracle for fuzz targets; defer the
RCG search to m3-10.

**Round 2 (2026-11-30), full read.** §6: Singularity measures resource use "by counting
the number of executed instructions rather than measuring absolute running time, as the
latter strategy is too noisy"; a light version counts only method entries and loop
headers. This is direct support for a deterministic work counter, not wall time, as the
hang oracle in our fuzz targets (synthesis § 4.1, T5).
