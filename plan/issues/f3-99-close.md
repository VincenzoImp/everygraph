---
title: F3 close: dogfood, simplification pass, official window, report
milestone: F3 · Communities and hierarchy
labels: type:infra, area:foundations, P0, risk:low, size:M, later
---
**Goal.** Close F3 as every milestone closes (REPORT § 9.1; CLAUDE.md § 6 "Product quality", § 10).

**Context.** "Closed" did not mean "done" in M3 and M4: misses went unrecorded and leftovers went to closed issues (REPORT § 1 item 5, § 3.1 D-06 to D-11). This issue checks that every F3 issue closed on evidence.

**Design.**
- **Dogfood pass.** An agent uses community detection as a user would, through the CLI and Python, on lj, orkut, roadNet-CA, web-google and Friendster under a budget, and on the user stories of `docs/api-sketch.md` that involve communities and the hierarchy. Each problem becomes an issue.
- **Cleanup and simplification pass** (REPORT § 6.13). For each module of `everygraph-community`: can it be smaller, with fewer types or variants, without losing a needed feature? One schedule only ({{#f3-02-leiden-schedule}}); one aggregation unless {{#m4-12-performance-pass}} recorded why two stay; `lab/b2-leiden`, `9f0476a5d069:lab/m1-02-ooc-leiden`, `9f0476a5d069:lab/m1-04-det-leiden-scaling` and `9f0476a5d069:lab/m1-05-hierarchy-shaping` frozen or deleted now that production has their features. `cargo machete`, dead-code lints and unused public items: none left. A `cargo-mutants` audit of the community crate: a test that no mutant can fail is rewritten or removed.
- **Official window.** The coordinator runs `everygraph-bench run leiden --official` and the references (GVE-Leiden, NetworKit, igraph) once, with the commands the F3 issues handed back.
- **Report** `docs/reports/F3.md`: each exit criterion of {{#f3-00-epic}} with its evidence; each comparison with the best known implementation and its gap; what slipped and why; source and test lines per crate.

**Acceptance criteria**
- [ ] Every F3 issue is closed with evidence beside each ticked box, or its leftover is in a named open issue.
- [ ] The simplification pass opened one pull request, and the coordinator found no unused or duplicated code after it.
- [ ] The official result files exist and the report cites them.

**Depends on** {{#f3-01-leiden-registry}}, {{#f3-02-leiden-schedule}}, {{#f3-03-quality-mode}}, {{#f3-04-level-strength}}, {{#m4-04-ooc-leiden}}, {{#m4-05-quality-gates}}, {{#m4-07-map-hierarchy}}, {{#m4-10-per-region-jobs}}, {{#m4-11-labelled-binning}}, {{#m4-12-performance-pass}}, {{#m4-13-relative-tolerance}}, {{#m4-17-friendster-hierarchy}}, {{#m4-18-weighted-hierarchy}}, {{#m4-19-leiden-thread-budget}}, {{#m6-10-communities-python}}
