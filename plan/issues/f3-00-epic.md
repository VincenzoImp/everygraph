---
title: F3 epic: communities and hierarchy
milestone: F3 · Communities and hierarchy
labels: type:epic, area:community, P0
---
Tracking issue for milestone F3 (`docs/research/review-2026-12/REPORT.md` § 9.1, item 3).

**Goal.** Deterministic community detection that a user reaches from the CLI and Python through the operation registry, that runs on Friendster under a budget smaller than its in-RAM need with the same bits as in RAM, and that builds the hierarchy the map reads. Quality is compared with the best references, like for like, on six graph families.

**Where we stand** (REPORT § 4.3; official references file `bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`, orkut, 16 threads; settings differ per tool, so these are positions, not ratios): lab async Leiden 2.52 s (Q 0.689–0.697), lab deterministic 5.23 s (Q 0.688), GVE-Leiden 1.62 s (Q 0.645–0.650), NetworKit Leiden 5.55 s (Q 0.662–0.680). The product Leiden exists (`crates/everygraph-community`) but no user can call it: dispatch lives below the community crate (REPORT § 1 item 4). Out of core, the product's deterministic Leiden read 305–331 GB at 8 GiB on Friendster (ADR 0029), and about 70% of the level-0 bytes come from per-node refinement draws (r3 T1). Deterministic Leiden costs 2.4–3.0× async at 16 threads and 0.95–1.24× at one thread (`9f0476a5d069:lab/m1-04-det-leiden-scaling/README.md`, exploratory): the price is in the parallel execution.

**How it runs.** The lanes, their crates and the order of their blocks are in `docs/ROADMAP.md`, "F3's and F4's lanes". Almost all of F3 is one crate, `everygraph-community`, so its feature work is one lane with a queue of blocks: the map tree first (F4's layout waits for it), then the entry's tight plan with the thread-independent peak, the strength of each level with weighted hierarchies, Leiden beyond RAM once F2's read modes have their resident share, and the performance pass. Beside it run the Quality lane (the protocol and the references, outside the crate), the Python lane ({{#m6-10-communities-python}}, after F2's exposure) and the experiments, in the long-run queue. Each lane's findings go to its findings issue: {{#f3-70-community-findings}}, {{#f3-71-quality-findings}}, {{#f3-72-communities-python-findings}}.

**Exit criteria** (no numeric targets; REPORT § 8.2)
- [ ] Leiden through the registry, in the CLI and Python: {{#f3-01-leiden-registry}}, {{#m6-10-communities-python}}
- [ ] The schedule chosen by r3 E1 and built: {{#f3-02-leiden-schedule}}
- [ ] Out of core: {{#m4-04-ooc-leiden}}. Deterministic Leiden on Friendster under a budget smaller than its in-RAM need completes with the in-RAM hash; a budget below the smallest feasible one is refused with that smallest budget named
- [ ] Peak independent of threads: {{#m4-19-leiden-thread-budget}}
- [ ] Quality: {{#m4-05-quality-gates}} (protocol and references on six families), {{#f3-03-quality-mode}}, {{#m4-13-relative-tolerance}}, {{#f3-04-level-strength}}
- [ ] Hierarchy: {{#m4-07-map-hierarchy}}, {{#m4-10-per-region-jobs}}, {{#m4-11-labelled-binning}}, {{#m4-17-friendster-hierarchy}}, {{#m4-18-weighted-hierarchy}}
- [ ] Speed compared with the best known implementation, gaps recorded with cause and issue: {{#m4-12-performance-pass}}
- [ ] The lanes' findings: {{#f3-70-community-findings}}, {{#f3-71-quality-findings}}, {{#f3-72-communities-python-findings}}
- [ ] Milestone close: {{#f3-99-close}}

**Not in F3.** Label propagation (CDLP) is in F2 ({{#m4-09-label-propagation}}). Community comparison tools are in 0.2 ({{#m4-08-community-tools}}). Per-community summary statistics serve the map's labels and are in F4 ({{#m4-16-community-summary-stats}}). Stable community ids across rebuilds belong to 0.x · Dynamic.

**Risk** (REPORT § 9.1, risk 1). Out-of-core deterministic Leiden. Option B, the recommended schedule, has no published source; only r3 E1 can support it (`docs/research/review-2026-12/coherence.md` § 2.2 row 18). The escape hatch is option E, a seeded relabelled working copy (lab: 1.28× and 1.43× of in RAM under 8 and 4 GiB, async, FINDINGS § M1-02).
