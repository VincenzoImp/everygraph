---
id: blelloch-2012-internaldet
title: Internally Deterministic Parallel Algorithms Can Be Fast
authors: Guy E. Blelloch, Jeremy T. Fineman, Phillip B. Gibbons, Julian Shun
year: 2012
venue: PPoPP 2012
doi: 10.1145/2145816.2145840
record: crossref:10.1145/2145816.2145840
local: /home/tux/graphlab/papers/kernels/2012-blelloch-internally-deterministic.pdf sha256:64e6a0dafec7593150d6c1c688a4e066640b51d180738a60cf0be65422d3f126
read: full
read_parts: [§1–7, Figs. 3–7, Tables 2–3] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [dhulipala-2020-connectit, fedorov-2023-detunionfind, shun-2013-priorityupdate, shun-2014-phasehash, nguyen-2014-detgalois]
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Nested parallelism, commutative linearizable operations and deterministic reservations. Deterministic BFS: frontier vertices priority-write their position to unvisited neighbours; the same tree as a sequential queue BFS.

**Results, with their conditions.** 4 × X7560 (32 cores, 64 hyper-threads), median of 3. BFS deterministic vs nondeterministic at 64 hyper-threads (Table 3c): random-local 0.255 vs 0.226 s; rMat 0.345 vs 0.294; 3D grid 0.343 vs 0.322 (1.07–1.17×; 1.17–1.50× on one thread). MIS: deterministic faster (0.047 vs 0.051).

**Limits.** 2012 hardware, small graphs, BFS not direction-optimizing.

**Takeaways for Everygraph.** Deterministic BFS parents cost ≤ 1.2× here; our 5.4× gap to GAP has another cause (see beamer-2015-gap). Evidence for the determinism ADR (D14).

**Safe claims and do-not-claim.** Safe: "deterministic BFS trees cost about 1.1× on 64 hyper-threads (PPoPP'12)." Do not generalize to direction-optimizing BFS.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt as evidence in the determinism ADR.
