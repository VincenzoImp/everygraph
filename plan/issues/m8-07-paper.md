---
title: System paper
milestone: 0.x · Project
labels: type:docs, area:launch, P2, risk:medium, size:L, later
---
**Goal.** A peer-reviewed description of Everygraph with a reproducible artifact, so the project has a citable reference and its evaluation meets a reviewer's standard.

**Context**
- Candidate venues: VLDB or SIGMOD (systems or demo track), IEEE VIS (the map), a software journal.
- The review narrowed two claims (REPORT § 3.3, § 4): deterministic parallel Leiden exists elsewhere in RAM (clust-libreville-rs), and residency sized from the budget exists in GraphMP, NXgraph, G-Store, ChunkGraph and TurboGraph++. What is new in ours (REPORT § 4): identical results across threads, platforms, budgets and storage tiers, in memory and out of core, at 10^9 edges; a hierarchical map of a 10^9-edge graph with exact numbers per level, under a budget, byte-identical; a planner that guarantees memory exactly and adapts from rates measured in the run.
- Every claim needs an official number and a like-for-like comparison (CLAUDE.md § 3); the comparisons come from {{#m8-03-public-benchmarks}}.

**Design**
- Contributions chosen only from what the 0.1 report and the benchmark report measured.
- Related work from the review's cards (`docs/research/review-2026-12/register.md`): out-of-core systems (r1), kernels (r2), communities (r3), maps (r4), storage (r5), systems (r6).
- Negative results worth publishing, each with its evidence: the streamed gap is the read mode, not streaming (r1 P1); the time model fails out of sample (r11 E3); segmented indexing costs union–find 1.47–1.56× (r8 E1).
- The artifact: the benchmark kit and the result files, for reproducibility badges.

**Acceptance criteria**
- [ ] A submitted draft; every number in it names its result file.
- [ ] The artifact reproduces the paper's tables with the kit.

**Depends on** {{#m8-03-public-benchmarks}}, {{#m8-08-release}}
