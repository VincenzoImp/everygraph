---
title: The planner's default budget, thread rules and read modes hold on measured runs
milestone: F2 · Engine on every machine
labels: type:experiment, area:engine, P1, risk:medium, size:M
---
**Goal.** The rules of the planner that rest on one measurement or on a placeholder are measured on the matrix and on the three platforms, and are kept, changed or removed by the result. Split out of {{#f1-36-planner-v2-leftovers}} (its evidence A/Bs) and {{#f2-18-matrix-extensions}} (its default-budget cells and thread rules) on 2026-12-06; f1-36 keeps the correctness checks.

**Context**
- The default budget is `min(share × limit, available at run start − reserve)` (ADR 0031, `docs/ux-contract.md` P-11, `everygraph_core::memory::system`). The share (four fifths, DuckDB's default) and the reserve taken off what is available are placeholders until these cells run (f1-36, leftover 3b). These cells gate the no-OOM guarantee at the default budget.
- Threads: physical cores, fewer only while the plan's peak is above the budget; a scan whose stream does not fit reads the map on its threads rather than streaming on fewer. This rests on one time ratio: livejournal PageRank at 190 MB, a stream on 15 threads 2.09× the map on 16, equal bytes, load average 186 (PR #625).
- Read mode: direct only when M < S and the page cache does not already hold the data part; buffered otherwise (f1-36, Design step 2; r11 G1 and E4b evidence, exploratory).

**Acceptance criteria**
- [ ] Default budget cells on Linux, macOS and Windows: runs at the planner's default with other memory held by a second process at run start; no OOM, the default leaves the other processes enough, and on macOS the process's peak against what the query called available. The share and the reserve are kept, or changed, by the result
- [ ] The memory query runs on the Linux, macOS and Windows GitHub runners and the default budget there follows the rule (a CI job; a Windows test inside a job object with a memory limit)
- [ ] Two thread rules of the planner, each provisional on one measurement: a scan whose stream does not fit reads the map on its threads rather than streaming on fewer (livejournal PageRank 2.09×, PR #625), and whether a run to a checkpoint keeps its threads (once a kernel has a checkpoint; f1-36, leftover 5b)
- [ ] The thread count does not collapse at the in-memory switch: the matrix found web-google PageRank going from 16 threads to 1 between 55 and 56 MiB, 13.9× [9.99, 14.39] slower than the forced in-memory plan (PR #522, exploratory). The matrix's regret table shows no such step.
- [ ] Data already in memory (mapped and resident, or a byte source in memory) runs with the in-memory settings, never the stream settings: PR #510 measured PageRank at 1.08× (orkut) and 1.15× (europe-osm) of the heap source when stream settings (4 MiB tasks, alternating scans) were applied to bytes in memory, and 1.03× with the in-memory settings (exploratory). An A/B on a social, a web and a road graph shows no such gap.
- [ ] A recorded interleaved comparison on Linux (exploratory): PageRank and a repeated components run on a web graph of the matrix, the chosen plan against the other read mode and against streaming, once with the page cache able to hold the data part and once not; time, bytes read, user and system CPU

**Depends on** {{#f1-36-planner-v2-leftovers}}, {{#f1-09-validation-matrix}}
