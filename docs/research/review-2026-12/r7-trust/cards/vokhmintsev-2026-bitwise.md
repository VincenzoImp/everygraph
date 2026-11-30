---
id: vokhmintsev-2026-bitwise
title: "Bitwise Reproducibility as an Incomplete Correctness Signal: A Structural Audit for Parallel Spectral GCMs"
authors: Dmitrii Vokhmintsev
year: 2026
venue: EarthArXiv preprint v1 (2026-06-30), not peer-reviewed
doi: 10.31223/X5FF5T
record: crossref:10.31223/x5ff5t
fulltext: https://eartharxiv.org/repository/object/13757/download/24129/
local: /home/tux/graphlab/papers/r7-trust/2026-vokhmintsev-bitwise-incomplete.pdf sha256:14cd3c2b97690c1652368526514c9b61a7f12e7de99f54a4551b0295e7625c84
read: abstract
read_parts: [cover sheet, abstract]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Problem and contract.** A checksum match on a short run is an inductive test of bitwise
reproducibility; it does not guarantee identity on longer runs. The author states four
source-level conditions (deterministic inner reductions, fixed-order outer reduction,
per-iteration state isolation, disjoint per-thread writes) under which output is
bit-identical for any thread count and run length, and audits a climate model against them.

**Limits.** Single author, not peer-reviewed, AI-assisted writing disclosed; one legacy
code. Low weight.

**Takeaways for Everygraph.** The point stands without the paper: our determinism suite
tests hashes on small graphs (inductive), and the rules R4–R6 of `sota-numerics.md` are
the structural conditions. Keep both: tests catch regressions, and review checks the rules.
No change.

**Safe claims and do-not-claim.** Do not cite as evidence; cite only as a stated argument.

**Citation leads.** Companion preprints (JPDC, JAMES submissions) — not chased.

**Decision proposed.** reject as evidence (weak source); kept as a negative-view check.
