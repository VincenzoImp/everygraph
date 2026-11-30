---
id: nguyen-2014-detgalois
title: Deterministic Galois: On-demand, Portable and Parameterless
authors: Donald Nguyen, Andrew Lenharth, Keshav Pingali
year: 2014
venue: ASPLOS 2014
doi: 10.1145/2541940.2541964
record: crossref:10.1145/2541940.2541964
local: /home/tux/graphlab/papers/kernels/2014-nguyen-deterministic-galois.pdf sha256:29e27d31fc59b359dfea8becd52881783bd0e5afa01dcdda7f182a8b8efe3d3a
read: partial
read_parts: [§1–2, §4–5, Figs. 4–8; §3 skimmed] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [blelloch-2012-internaldet]
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Deterministic interference-graph scheduling of Galois programs; output independent of threads and tuning ("portable, parameterless").

**Results, with their conditions.** 4 × E7-4860 and others, at maximum threads: nondeterministic Galois a median 4.2× faster than deterministic Galois and 2.4× faster than handwritten deterministic PBBS; CoreDet median 3.7× slowdown; BFS 1,700 rounds vs PBBS 11 (Fig. 4).

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Generic deterministic scheduling costs 2.4–4.2×: keep per-kernel structural determinism (min-root, write-min, fixed lanes), not a deterministic runtime. "Parameterless" is our rule that budget and chunking must not change the output.

**Safe claims and do-not-claim.** Safe: "generic determinism can cost 2–4× for fine-grain irregular codes." Do not cite it against kernels with structural determinism.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt as counter-evidence in the determinism ADR.
