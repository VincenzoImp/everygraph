---
id: prpack-2022
title: PRPACK (code)
authors: David Kurokawa, Chen Greif, David Gleich
year: 2022 (commit read)
venue: software
record: none (software)
code: https://github.com/dgleich/prpack @ 8462aa4161c8c1390455e48046f2ff52c9493cde (no licence file; igraph ships a copy)
read: code
read_parts: [prpack_solver.cpp, prpack_solver_sccgs.cpp] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Default method on graphs of 128+ vertices is "sccgs": strongly connected components in topological order, Gauss–Seidel inside each until its share of the tolerance is met, then normalize. SCCs above 512 vertices use a racy parallel in-place OpenMP loop (nondeterministic). "gserr" starts from 0 and uses 1 − Σx as a strict L1 error bound.

**Results, with their conditions.** Not covered at this read depth.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Solving SCCs in topological order makes the acyclic part exact in one sweep: useful for web, citation and DAG-heavy graphs, little for social graphs with one giant SCC. Per-SCC loops re-read edges, so out of core it is not one sequential pass per iteration. This is also why igraph's PageRank is not "20 iterations" (lab/m3-12-reference-runs README).

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor; no code reuse (no licence).
