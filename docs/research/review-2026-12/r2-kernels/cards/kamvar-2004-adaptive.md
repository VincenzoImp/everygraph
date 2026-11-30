---
id: kamvar-2004-adaptive
title: Adaptive Methods for the Computation of PageRank
authors: Sepandar Kamvar, Taher Haveliwala, Gene Golub
year: 2004
venue: Linear Algebra and its Applications 386
doi: 10.1016/j.laa.2003.12.008
record: crossref:10.1016/j.laa.2003.12.008
fulltext: Stanford preprint via the Wayback Machine
local: /home/tux/graphlab/papers/r2-kernels/2003-kamvar-adaptive.pdf sha256:b7a33aa7567a35ad801d9b621e91c8b77c04bbad573d5837639eb601fa2b80d1
read: partial
read_parts: [§4–6, Fig. 4] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Skip pages that have converged.

**How it works.** A page is frozen when |Δx_i|/x_i < 1e-3; its rows (and in MAPR its out-contributions) are filtered out of the matrix periodically; phases with tightening tolerances.

**Results, with their conditions.** LargeWeb (80 M nodes): MAPR cuts work by 26.2–27.8% and wall time by 20.3–21.6% to L1 residual 1e-3–1e-4 (Fig. 4). The iteration count rises slightly. A later replication (puzzlef/pagerank-optimization README, MIT) found no average gain from skipping converged vertices once the error is counted (README claim, not re-run).

**Limits.** Changes the fixed point unless a final full sweep runs; filtering rewrites the edge set.

**Takeaways for Everygraph.** Incompatible with our exact, deterministic contract.

**Safe claims and do-not-claim.** Do not claim: "skipping converged vertices speeds PageRank" without the error it introduces.

**Citation leads.** Sahu's dynamic frontier (sahu-2024-dynfrontier).

**Decision proposed.** reject.
