---
id: clustlibreville-2026-systems
title: clust-libreville-rs as a competitor (pointer to the r3 card)
authors: Ben Carrillo
year: 2026
venue: software (crates.io 0.1.1)
doi: 10.5281/zenodo.23516379
code: https://github.com/btraven00/clust-libreville-rs @ f78346f9961398538e82b01178ed01a0f6b212fd (MIT per the r3 card; the GitHub API reports the licence as "Other")
record: GitHub API (pushed 2026-11-28); r3 card `clustlibreville-2026`
read: secondary
read_parts: [r3-communities card clustlibreville-2026 (code read by r3); GitHub API metadata]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
**Problem and contract.** A Rust Leiden that claims the same labels for the same graph,
options and seed at any thread count, and across x86_64 and aarch64 (r3 card, quoting
docs/design.md). In RAM, no budget, kNN graphs of 10^4-10^6 vertices.

**Takeaways for Everygraph.** It narrows our novelty claim in the competitor table:
"deterministic parallel Leiden" is no longer ours alone. What stays ours, until measured
otherwise: the same labels across memory budgets and storage tiers, out of core, at 10^9
edges, inside a whole workflow. The matrix in synthesis.md now lists it. A same-machine
A/B (lj and orkut, 1 and 16 threads, label identity and time) belongs to the experiments
step; r3 owns it.

**Safe claims and do-not-claim.** Safe: "an MIT Rust crate claims thread- and
architecture-independent Leiden labels (clust-libreville-rs 0.1.1)". Do not say "no other
deterministic parallel Leiden exists".

**Decision proposed.** monitor as a competitor.
