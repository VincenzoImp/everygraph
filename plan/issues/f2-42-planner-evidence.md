---
title: The planner's thread rules and read modes hold on measured runs
milestone: F2 · Engine on every machine
labels: type:experiment, area:engine, P1, risk:medium, size:M
---
**Goal.** The rules of the planner that rest on one measurement or on a placeholder are measured on the matrix and on the three platforms, and are kept, changed or removed by the result. Split out of {{#f1-36-planner-v2-leftovers}} (its evidence A/Bs) and {{#f2-18-matrix-extensions}} (its thread rules) on 2026-12-06. The default budget is {{#f2-58-default-budget-holds}}'s (2026-12-08). The representation rules (compressed or raw, weights, views) are {{#f2-50-representation-measurements}}'s; the system in each record is {{#f2-48-reports-say-what-ran}}'s and the tight-limit run {{#f2-57-reserve-counts-what-the-plan-holds}}'s, which come first, and the macOS memory test is {{#f2-58-default-budget-holds}}'s. The sweep that plans otherwise than its cell came from {{#f2-48-reports-say-what-ran}} (2026-12-08): it is a question of the planner's inputs.

**Context**
- Threads: physical cores, fewer only while the plan's peak is above the budget; a scan whose stream does not fit reads the map on its threads rather than streaming on fewer. This rests on one time ratio: livejournal PageRank at 190 MB, a stream on 15 threads 2.09× the map on 16, equal bytes, load average 186 (PR #625).
- Read mode: direct only when M < S and the page cache does not already hold the data part; buffered otherwise (ADR 0031 step 2; r11 G1 and E4b evidence, exploratory).

**Acceptance criteria**
- [ ] Two thread rules of the planner, each provisional on one measurement: a scan whose stream does not fit reads the map on its threads rather than streaming on fewer (livejournal PageRank 2.09×, PR #625), and whether a run to a checkpoint keeps its threads (once a kernel has a checkpoint)
- [ ] The thread count does not collapse at the in-memory switch: the matrix found web-google PageRank going from 16 threads to 1 between 55 and 56 MiB, 13.9× [9.99, 14.39] slower than the forced in-memory plan (PR #522, exploratory). The matrix's regret table shows no such step.
- [ ] Data already in memory (mapped and resident, or a byte source in memory) runs with the in-memory settings, never the stream settings: PR #510 measured PageRank at 1.08× (orkut) and 1.15× (europe-osm) of the heap source when stream settings (4 MiB tasks, alternating scans) were applied to bytes in memory, and 1.03× with the in-memory settings (exploratory). An A/B on a social, a web and a road graph shows no such gap.
- [ ] A recorded interleaved comparison on Linux (exploratory): PageRank and a repeated components run on a web graph of the matrix, the chosen plan against the other read mode and against streaming, once with the page cache able to hold the data part and once not; time, bytes read, user and system CPU
- [ ] The thread rule of ADR 0013 (physical cores the process may use; all hardware threads only for a kernel whose entry declares an SMT gain) on two more machine shapes: the GitHub-hosted Linux arm64 runner (no SMT) and a server CPU with SMT (a named machine, or recorded as not reachable); per kernel, physical cores against all threads, interleaved, in-job ratios only
- [ ] The sweep and the cell plan the same on a cold file: on com-orkut, cold, the `chosen` cell at the threshold "in_memory on 16 threads" planned streamed with direct reads for PageRank and WCC where the sweep, also cold, planned in memory (PR #847; moved from {{#f2-48-reports-say-what-ran}}): find which input of the plan differs between the two (the limit, the memory free beside the run, the page cache) and fix the planner or the sweep

**Depends on** {{#f1-09-validation-matrix}}, {{#f2-48-reports-say-what-ran}}
