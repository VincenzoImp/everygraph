---
title: F0 epic: rework the existing code to the new design
milestone: F0 · Rework to the new design
labels: type:epic, area:foundations, P0
---
Tracking issue for milestone F0.

**Goal.** The code that exists meets the target architecture of the review of 2026-12 (`docs/research/review-2026-12/REPORT.md` § 6) before new features build on it. Each item of REPORT § 6.13 is reworked, merged or deleted. Existing code gets no exemption.

**The rule of F0.** A rework changes no result. The determinism grid (`crates/everygraph-determinism`), the oracle corpus (`crates/everygraph-oracle`) and the existing tests give the same answers before and after each pull request. Two items change what a user sees, and say so: the planner loses its predicted seconds ({{#f0-03-planner-time-model}}), and options that no use needs are removed ({{#f0-06-block-cache}}, {{#f0-08-leiden-variants}}). New capability (the segment lift, the sealed source with read modes, the registry entries, planner v2) is F1's ({{#f1-00-epic}}).

**Order of work.** F0 and F1 overlap where their files do not (REPORT § 9.1). A shared interface has one owner at a time (CLAUDE.md § 6): the `Source` trait and the edge-map driver ({{#f0-01-sources}}, then {{#f0-05-frontier-primitive}}, then {{#f0-06-block-cache}}), the planner ({{#f0-03-planner-time-model}}, then {{#f0-04-engine-crate}}). The test audit runs after the code it audits. {{#f0-01-sources}} and {{#f0-02-one-node-array}} both touch `edge_map/`, so the first pair to run is {{#f0-01-sources}} beside {{#f0-03-planner-time-model}}, with {{#f0-02-one-node-array}} after {{#f0-01-sources}}. The oracle's certificates ({{#m3-16-metamorphic-oracle}}, milestone F2) run from the start, so that every rework is checked by an oracle that catches wrong answers.

1. {{#f0-01-sources}}: six sources become three
2. {{#f0-02-one-node-array}}: five per-node containers become one type
3. {{#f0-03-planner-time-model}}: the time model and its constants are deleted
4. {{#f0-04-engine-crate}}: dispatch and the planner move to a crate above kernels and community
5. {{#f0-05-frontier-primitive}}: the frontier loop is written once
6. {{#f0-06-block-cache}}: the unwired block cache is deleted
7. {{#f0-07-ingest-ids}}: the id mapping was compared with a sort-based mapping; the dictionary stays (ADR 0008, 2026-12-05). Moved to F1 (P0): not a gate of the F0 close; it also lifts the dictionary above 2^26 keys
8. {{#f0-08-leiden-variants}}: Leiden options that no use needs are removed
9. {{#f0-09-lab}}: `lab/` code with a production counterpart is frozen or deleted
10. {{#f0-10-tests}}: tests that check nothing are rewritten or removed, in core, io, format and ingest (the crates F1 does not rewrite)
11. {{#f0-11-close}}: no unused or duplicated code; the F0 report
12. {{#f0-12-bench-inputs-from-product}}: benchmark inputs from the product; `lab/b1-core` goes (P2)
13. {{#f0-13-drift-checks}}: the drift sweeps find is caught at merge time (P1)

**Exit criteria**
- [x] Every item above except {{#f0-07-ingest-ids}} is closed (and f0-07 closed too, PR #620): reworked, merged or deleted, each with its evidence in its pull request
- [x] The determinism grid and the oracle corpus give the same hashes as at the start of F0 (met without a baseline from the start of F0: `docs/reports/F0.md`), except where an issue above records a removed option
- [x] `cargo machete` and the unused-public-item check of {{#f0-11-close}} find nothing in product crates
- [x] `docs/reports/F0.md`: source and test lines per crate before and after, what was deleted, what was kept and why
