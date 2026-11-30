---
id: beamer-2012-dobfs
title: Direction-Optimizing Breadth-First Search
authors: Scott Beamer, Krste Asanović, David A. Patterson
year: 2012
venue: SC 2012
doi: 10.1109/SC.2012.50
record: openalex:W4253426709
local: /home/tux/graphlab/papers/kernels/2012-beamer-dobfs.pdf sha256:46012bc4cd856757ab7598fbb38fa00a9c981b7b6662f0031eb968ed9dba4d50
code: see beamer-2015-gap (gapbs bfs.cc)
read: full
read_parts: [§I–VII, Tables I–IV, Figs. 1–16] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [beamer-2015-gap, shun-2013-ligra, dong-2024-pasgal, wen-2025-practicalbfs, then-2014-msbfs]
---
**Problem and contract.** BFS with parents on low-diameter graphs; top-down wastes most edge checks in the middle levels.

**How it works.** Bottom-up step: each unvisited node scans its neighbours and stops at the first frontier member; only the child writes, no atomics. Switch top-down → bottom-up when m_f > m_u/α and growing; back when n_f < n/β and shrinking.

**Results, with their conditions.** 2 × E5-2680 (16 cores), 64 sources, allocation included: α = 14, β = 24 (Figs. 8–9); 2.4–7.8× over a top-down-with-check baseline, mean 3.9× (Fig. 10), within 10% of an oracle.

**Limits.** Low-diameter graphs only; machine-tuned constants; directed graphs need the transpose.

**Takeaways for Everygraph.** The bottom-up rule gives the smallest valid parent with ascending lists: determinism is free in bottom-up rounds. For semi-external sources a bottom-up round reads in-lists in node order, which streams (inference). Re-tune α/β on the 7950X.

**Safe claims and do-not-claim.** Safe: "Direction optimization gave 2.4–7.8× on a 16-core 2012 machine." Do not claim α/β optimal here.

**Citation leads.** Yasui et al. (NUMA DO-BFS); Ligra-DAT (TST'26, density-scaled threshold).

**Decision proposed.** adopt (in use); keep the bottom-up parent rule; experiment: re-tune α/β.
