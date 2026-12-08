---
title: LCC when the data does not fit: chunked triangle listing in bounded memory
milestone: G · Graphalytics
labels: type:feature, area:algorithms, P1, risk:high, size:L, later
---
**Goal.** Local clustering coefficients (Graphalytics definition) run on datasets whose oriented adjacency does not fit the budget, with results identical to the in-memory kernel.

**Context**
- LCC out of core is the known weak case for graph500-30: intersection reads many lists at random (`plan/issues/m8-11-graphalytics-eligibility.md`).
- MGT (Hu, Tao, Chung, SIGMOD 2013): exact triangle listing with Θ(m/M) passes over the oriented graph; PDTL gives its parallel split. Per-node counts need O(n) memory.
- The in-memory kernel and the forward adjacency are {{#m3-08-triangles}}'s. Hub lists and their records: {{#m1-17-chunked-hub-records}} kept records whole in version 1; its common-neighbour count (`9f0476a5d069:lab/m1-17-chunked-hub-records`, `ch ab`) is where chunks gain, when the hub is not held raw. A chunk directory for hub blocks past RAM is a later block codec value (`docs/spec/eg-adjacency.md` § 4).

**Design.** MGT: load a chunk of the oriented adjacency that fits the budget, stream the whole oriented graph against it, count triangles whose lowest edge is in the chunk; per-node counts in fixed node blocks with integer sums, so the chunk count and order cannot change the result. The chunk size comes from the budget; the plan states the number of passes.

**Acceptance criteria**
- [ ] Per-node triangle counts and LCC identical to the in-memory kernel on the oracle corpus and on orkut, at three budgets (one forcing many chunks) and 1 and 16 threads.
- [ ] The registry entry's counted work gives the passes as a function of the budget; the no-OOM suite covers it.
- [ ] LCC on the largest Graphalytics datasets under this host's memory, times recorded; each SLA breach has its cause and an issue.

**Depends on** {{#m3-08-triangles}}, {{#f2-01-read-mode-residency}}, {{#g-01-datasets-ingest}}
