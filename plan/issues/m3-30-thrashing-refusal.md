---
title: Thrashing is stopped: switch to direct streams at a pass boundary, or refuse
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P1, risk:medium, size:M, lab-evidence
---
**Goal.** A run in the mapped regime that re-reads the graph many times over, because the page cache keeps too little of it, does not slow to a crawl. At the next pass boundary it switches to the streamed regime with direct reads when the kernel has one; otherwise it stops with a refusal that names what would work.

**Context**
- The tracer ran 460–648 s while thrashing before it was killed (`bench/results/tracer/20261125T122609Z-3e764d115d86.jsonl`, rows 9, 11–12). Cliff C18: thrashing is never refused (`docs/research/review-2026-12/audit/cliffs.md`).
- The cgroup monitor and the threshold come from {{#f2-21-cgroup-monitor}}'s monitor experiment.
- The replay of #566 (2026-12-06) gives the first thresholds: file refaults past the data size at 65.6 s and pressure `full` past 10 s at 81.3 s, against an OOM kill at 559.8 s (comment on #566).
- Switches happen only at pass boundaries, never change bits (D14), and are run facts (REPORT § 6.8 step 3; {{#f1-02-result-model}}).

**Design.** Spark's adaptive execution changes a plan between stages from measured statistics; we do the same between passes. The monitor reads the run's file refaults per pass (`memory.stat` `workingset_refault_file` of the process's cgroup, or read bytes from `/proc/self/io` against the bytes a pass needs) between passes. When one pass re-reads more than the data it needs by the monitor's threshold, the executor switches the data source to the streamed direct source ({{#f2-01-read-mode-residency}}) for the next pass, if the kernel supports it; else it stops with a refusal that names a larger budget. Where the platform gives no refault count (macOS, Windows), the monitor uses bytes read where available, and says in `explain` that it cannot watch otherwise.

**Acceptance criteria**
- [ ] Friendster PageRank mapped under a budget far below its working set switches to the direct stream within two passes; hashes equal the in-memory run.
- [ ] A kernel with no streamed form stops with the refusal and "Nothing was changed."
- [ ] A run that does not thrash is never switched: the corpus and the no-OOM matrix ({{#m3-10-no-oom-ci}}) pass unchanged.
- [ ] The switch is recorded in provenance and shown by `explain`.

**Depends on** {{#f2-21-cgroup-monitor}}, {{#f2-01-read-mode-residency}}, {{#f1-02-result-model}}
