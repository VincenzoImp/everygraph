---
title: Validation matrix: views against their parent, sweeps of fixed constants, a slow drive that also throttles mapped reads
milestone: F2 · Engine on every machine
labels: type:infra, area:bench, P2, risk:low, size:M
---
**Goal.** The matrix checks the three things the first harness could not.

**Context.** Proposed by {{#f1-09-validation-matrix}} (PR #522): no planner path plans a view yet, so "a view never needs more than its parent" (ADR 0030) is untested; fixed constants (segment, block, window, grain) have no product override, so "a constant is accepted only where the result is flat across the matrix" cannot be checked; the slow-drive limiter throttles positional reads only, so a mapped plan reads a warm page cache and slow-drive ratios against it are not fair (roadnet-ca k-core streamed at 127–150× the mapped plan).

**Acceptance criteria**
- [ ] The `scale` subset (path-29, uniform-29, rmat-29; PR #551) is re-run after PR #546: PageRank at exactly its smallest budget was OOM-killed on uniform-29 and rmat-29 before the process-wide ledger; the cells pass or each failure has an issue.
- [ ] The matrix report pairs regret by round (the paired-round statistics of #529), not an unpaired bootstrap.
- [ ] A matrix cell plans and runs a view and checks its memory against its parent's.
- [ ] A sweep varies each fixed constant through a bench-only override and reports whether the result is flat across the validation subset.
- [ ] The slow-drive shape throttles mapped reads too (or evicts the file before each mapped run), and the report says which.
- [ ] Default budget cells on Linux, macOS and Windows: runs at the planner's default with other memory held by a second process at run start; no OOM, the default leaves the other processes enough, and on macOS the process's peak against what the query called available. Until they pass, the share (four fifths) and the reserve taken off what is available are placeholders (`everygraph_core::memory::system`, P-11, {{#f1-36-planner-v2-leftovers}}, 3b).
- [ ] Two thread rules of the planner, each provisional on one measurement: a scan whose stream does not fit reads the map on its threads rather than streaming on fewer (livejournal PageRank 2.09×, PR #625; {{#f1-07-planner-v2}} slice 2), and whether a run to a checkpoint keeps its threads (once a kernel has a checkpoint; {{#f1-36-planner-v2-leftovers}}, 5b).
- [ ] `SET_WORDS` measured on the matrix: BFS (`Plan::frontier_set`) on road (roadNet-CA, europe-osm), social (orkut) and web graphs at 1 and 16 threads, `SET_WORDS` in {8, 16, 32, 64}, instructions and cycles per level, interleaved; the value kept only where the result is flat (provisional on one round on roadNet-CA on a loaded host, PR #697).

**Depends on** {{#f1-09-validation-matrix}}
