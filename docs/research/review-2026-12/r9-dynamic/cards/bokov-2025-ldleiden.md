---
id: bokov-2025-ldleiden
title: "LD-Leiden: Local Parallel Community Detection in Large Dynamic Networks"
authors: Grigoriy Bokov, Aleksandr Konovalov, Anna Uporova, Stanislav Moiseev, Ivan Safonov, Alexander Radionov
year: 2025
venue: arXiv preprint (revised 2026)
arxiv: 2502.18497
record: arxiv:2502.18497
fulltext: https://arxiv.org/abs/2502.18497
local: /home/tux/graphlab/papers/dynamic/2025-ld-leiden.pdf sha256:345b546786bcc9f3573b998c8bd53c7d0795c1759abd5b723e712e8cf24308ca
code: none checked
read: partial
read_parts: [abstract, §I contributions, §III method (frozen snapshot stages, mini-batch acceptance, linear aggregate repair), Table IV, stability paragraph (lines 470–490 of our text copy)]
retrieved: 2026-11-30
area: r9-dynamic
cites: [sahu-2024-dfleiden]
cited_by: []
---
**Problem and contract.** Local dynamic Leiden that keeps refinement and aggregation
state, repairs aggregates exactly, and states a deterministic consistency rule for
additive updates.

**How it works.** Parallel stages read a fixed snapshot of community state; accepted
moves are applied in mini-batches in which no community is both a source and a target;
by linearity the repaired aggregate weights equal those of a full rebuild (§III, lines
64–72, 208, 275 of our text copy).

**Results, with their conditions.** 48.77× faster than warm-started leidenalg over nine
100-batch real streams, 6.94× faster than DF-Leiden, final modularity ratio 0.996
(Table IV); 5.22× mean speed-up from 1 to 64 threads; final modularity varies 0.38% on
average and 1.49% at worst across 1–64 threads, against 5.11% and 11.87% for DF-Leiden
(stability paragraph). All confirmed at the text.

**Limits.** Still not bit-identical across thread counts; the authors call the method
path-dependent and recommend periodic full refresh (earlier report; not re-located in
this pass).

**Takeaways for Everygraph.** The closest published design to a deterministic
incremental Leiden: frozen-state rounds plus a conflict-free acceptance rule. The
remaining nondeterminism (0.38% Q) comes from what is not ordered; Everygraph would need
a total order on moves within a round. The exact aggregate repair needs integer weights
(m4-06). Supports m9-04's research item; no reservation.

**Safe claims and do-not-claim.** Safe: "LD-Leiden's final modularity varies 0.38% on
average across 1–64 threads, against 5.11% for DF-Leiden." Do not call it deterministic.

**Citation leads.** r3 has this paper too (`2025-bokov-ld-leiden.pdf`); Grappolo;
NetworKit PLM.

**Decision proposed.** monitor; cite in the m9-04 research note.
