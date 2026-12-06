---
title: Research epic: tracks that may end with "not worth it"
milestone: Research
labels: type:epic, area:engine, P2, later
---
Tracking issue for the research tracks (REPORT § 9.5).

**Goal.** Answer each open research question with a measurement and a written go or no-go, without gating a release.

**Rule.** Each track asks one question, names the measurement that answers it, and ends with a written go or no-go. "Not worth it" is a valid result; its prototype is then deleted or frozen under `lab/`. Production systems are the first source of ideas, papers the second. Nothing here gates a release.

**Tracks**
- {{#rs-01-io-aware-leiden}}: I/O-aware deterministic Leiden beyond the F3 schedule (options B or D).
- {{#rs-02-frontier-residency}}: which records stay resident for frontier kernels.
- {{#rs-03-cost-model}}: a cost model across plans, a budget split across holders, a robust pick; only if the matrix shows regret of the simple planner.
- {{#m1-08-memory-bandwidth}}: partition-centric PageRank with lane bits (with r8 E2).
- {{#rs-04-fully-external-form}}: the form of fully external PageRank and WCC (r8 E3), before {{#x-scale-02-external-node-state}} builds it.
- {{#m9-12-dp-map-export}}: a differentially private map export.
- {{#m9-15-cells-end-to-end}}: power-diagram cells against nested discs, end to end.
- {{#rs-05-incremental-leiden}}: incremental Leiden and stable community ids and map updates.
- {{#rs-06-review-batch-c}}: the last experiments of the review of 2026-12 (generality, r3 E1, Icebug); it decides {{#f3-02-leiden-schedule}}.
- {{#rs-07-direct-reads-macos-windows}}: direct reads on macOS and Windows, only with a measured gain.
- {{#rs-08-ego-and-alluvial-views}}: a local ego view and an alluvial comparison of partitions, only with evidence of value.
- {{#rs-09-past-1e10-edges}}: routes past 10^10 edges for frontier kernels, Leiden and the map (ROADMAP goal 3).
- Also here: {{#m9-05-gpu-layout}}, {{#m7-07-distance-index}}, {{#m1-16-codec-0124}}, {{#m2-20-archival-codec}}.

**Exit criteria**
- [ ] Each track has its written go/no-go with result files; a go opens a product issue.
