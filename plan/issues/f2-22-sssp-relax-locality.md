---
title: SSSP on Buckets back to the old speed on low-diameter graphs, road gains kept
milestone: F2 · Engine on every machine
labels: type:experiment, area:algorithms, P1, risk:medium, size:M
---
**Goal.** SSSP on `Buckets` ({{#f0-05-frontier-primitive}}, PR #548) is as fast as the near-far version it replaced on social and web graphs, and keeps its gains on road graphs. If it cannot, the cause is recorded.

**Context.** PR #548 replaced SSSP's near and far sets by `Buckets` keyed by `⌊d / Δ⌋`, with the rounds of a bucket in a `Frontier`. Interleaved A/B, exploratory, 16 threads, raw source, head / base: web-google 1.254 [1.158, 1.411] (slower), orkut about 1.2 (1.180 [0.735, 1.210] in one run, 1.203 [1.019, 1.938] in another); roadnet-ca 0.711 [0.582, 0.845] and europe-osm 0.421 [0.244, 0.440] (faster). Results are the same bits.
- The work is the same: at one thread both builds make the same relaxations (1,617,317 improvements on both).
- The same relaxations wait longer on memory: `Step::relax` samples 5,686 → 8,695, cycles +29% with fewer instructions, DRAM demand fills +20% (review of PR #548).
- `Buckets`' own per-pop work is not the cause.

**Question.** Why does the same set of relaxations take 20% more DRAM fills? A lead: the old code relaxed each step's nodes in id order, from a bitset scan; the new code relaxes them in the order of the bucket lists, which follows the order in which nodes were lowered. If so, a round's nodes in id order (a sort of the popped list, or the old bitset listing for large rounds) may restore the locality. Measure before choosing.

**Also here** (not run in PR #548: the 8 GiB task limit): SSSP and strong components on twitter-sym at 16 threads, base (`origin/main` before #548) against head, interleaved. SSSP's per-entry costs alone are 19 GiB.

**Acceptance criteria**
- [x] The cause of the extra DRAM fills is found, with counters (`perf stat`: cycles, instructions, DRAM demand fills) for both builds at 1 and 16 threads.
- [x] SSSP on web-google and orkut is back to at most the old build's time (an interleaved A/B whose interval reaches 1), or the cause is recorded and the gap gets an issue.
- [x] The road gains stay: roadnet-ca and europe-osm not slower than in PR #548 (interleaved A/B).
- [x] SSSP and strong components on twitter-sym, 16 threads, interleaved A/B against the old build, ratios with intervals in the pull request.
- [x] Result hashes identical on the determinism grid and the oracle corpus.

**Depends on** {{#f0-05-frontier-primitive}}
