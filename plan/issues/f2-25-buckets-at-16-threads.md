---
title: Buckets scales at 16 threads without more scratch than k-core declares
milestone: F2 · Engine on every machine
labels: type:feature, area:algorithms, P1, risk:medium, size:M
---
**Goal.** SSSP on `Buckets` at 16 threads is at least as fast as the near-far version it replaced on social and web graphs, and k-core keeps its declared scratch of 8 B/node.

**Context.** {{#f2-22-sssp-relax-locality}} (PR #563) fixed the one-thread slowdown (a failed store-to-load forward). At 16 threads SSSP on web-google is still 1.146 [1.029, 1.416] of the pre-`Buckets` build, orkut 1.141 [0.821, 1.263] (exploratory; `docs/FINDINGS.md` § F2-22). What remains is `Buckets`' own work: on orkut its pops take 64 ms a run, against about 37 ms of near-far work in the old build. Reading each key once in the distribution brought web-google to 0.98 and orkut to 1.12, but needs 24 B of scratch per moved node, and k-core's entry declares 8.

**Design.** Count-and-scatter into the bucket lists with each key read once, inside 8 B/node of scratch (as GBBS's bucketing does with its counts pass); or, if it cannot fit, give SSSP its own declared scratch and leave k-core's unchanged. Road graphs keep their gains.

**Acceptance criteria**
- [ ] Interleaved A/B at 1 and 16 threads on web-google, orkut, roadnet-ca and europe-osm against the near-far build of PR #548's base, with intervals; the same result hashes.
- [ ] k-core's and SSSP's declared scratch hold against `Budget::peak` on the oracle corpus.

**Depends on** {{#f2-22-sssp-relax-locality}}
