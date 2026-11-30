---
id: lemieux-2018-perffuzz
title: "PerfFuzz: Automatically Generating Pathological Inputs"
authors: Caroline Lemieux, Rohan Padhye, Koushik Sen, Dawn Song
year: 2018
venue: ISSTA 2018
doi: 10.1145/3213846.3213874
record: crossref:10.1145/3213846.3213874
fulltext: author copy taken by the earlier review (papers/testing)
local: /home/tux/graphlab/papers/testing/2018-lemieux-perffuzz.pdf sha256:d90f72e56ab3c3d45ac8b2e993264f14eb6f945130459f4c2acc70121df99066
read: partial
read_parts: [abstract, §1–3 (wf example, Algorithm, newMax), §4–5.1 (setup, Defs. 7–8, Fig. 3–4), §6 threats skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [petsios-2017-slowfuzz]
cited_by: []
---
**Problem and contract.** Generate inputs that make one part of a program run very
often (hot spots), not just inputs with a long total path. Cost = per-edge execution
counts; deterministic.

**How it works.** AFL extension. Feedback is a map from each CFG edge to its hit count
for one input. Keep a child if it adds coverage **or** sets a new maximum count for
**any** edge (`newMax`, Algorithm 1 line 9). Inputs that hold a current maximum are
favored. A scalar objective (total path length, SlowFuzz) gets stuck in local maxima;
the multi-dimensional one does not (§5.1). §3 notes the same scheme works for other
keys, e.g. bytes allocated per malloc site; not evaluated.

**Results, with their conditions.** libpng, libjpeg-turbo, zlib (decompression driver),
libxml2 (OSS-Fuzz drivers), 6 h, max input 500 bytes, 20 repetitions (§4). Versus
SlowFuzz: max hot spot 5×–69× higher, path length 1.9×–24.7× longer (abstract, §5.1).
Micro-benchmarks (insertion sort, PCRE URL regex, wf) reach known quadratic behaviour.

**Limits.** Small inputs (500 B); single-threaded C; counts are AFL bucketed; no
memory key evaluated.

**Takeaways for Everygraph.**
1. A decompressor is a standard target here (zlib). Our text reader's zstd/gzip path
   should get the same oracle: per-input work counters (bytes decoded, lines, frames)
   with a "new maximum of any counter" retention — cheapest as a libFuzzer custom
   counter or simply an assertion of a ratio bound per counter.
2. For m3-10, PerfFuzz's map-of-maxima maps to "untracked bytes per phase tag"
   (Challenge 3.3); the paper motivates it but did not test memory keys.
3. Deterministic counts make findings reproducible; no wall-clock thresholds in tests.

**Safe claims and do-not-claim.** Safe: "per-edge maxima as fuzzing feedback found 5–69×
hotter spots than SlowFuzz on four C libraries (6 h × 20)". Do not claim it was shown for
memory.

**Citation leads.** SlowFuzz; MemLock; HotFuzz (NDSS 2020); Badger; libFuzzer
`-use_value_profile` and extra counters (`__sancov_cntrs`).

**Decision proposed.** monitor; reuse the map-of-maxima idea in m3-10 and in the text
fuzz target only as a ratio assertion now.
