---
id: shun-2013-priorityupdate
title: Reducing Contention Through Priority Updates
authors: Julian Shun, Guy E. Blelloch, Jeremy T. Fineman, Phillip B. Gibbons
year: 2013
venue: SPAA 2013 (a PPoPP'13 poster also exists)
doi: SPAA DOI not verified; poster 10.1145/2517327.2442554; book chapter 10.1145/3018787.3018794
record: crossref:10.1145/2517327.2442554 (poster)
local: /home/tux/graphlab/papers/kernels/2013-shun-priority-update.pdf sha256:12b6f71c9e219cb9c979441fe2c67d582ac311cba63b9c33a7e5cbfd07c087a8
read: full
read_parts: [§1, 3.1, 4, 5, Figs. 1–3, 7–9, Table 2a–d; §3.2 skimmed] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [blelloch-2012-internaldet]
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Priority update (write-with-min): read, compare, CAS only if better; it commutes, so it is deterministic.

**Results, with their conditions.** 4 × Nehalem-EX (40 cores, 80 hyper-threads): under high sharing about 100× faster than plain write, fetch-and-add or CAS (Fig. 3). BFS (Table 2a), priority update vs test-and-set: 3D grid 0.307 vs 0.25 s; random-local 0.247 vs 0.16; rMat 0.306 vs 0.211; 4-comb 0.08 vs 0.066; exponential 0.199 vs 0.097 (1.2–2.05×). Plain-write BFS on 4-comb 0.954 s.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Our top-down parent must read, test, then CAS-min. Expect at most 2× against nondeterministic test-and-set, and only in top-down rounds. Test: a write-min vs store microbenchmark on 8 hot locations at 16 threads.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt (check that our code reads before it CASes).
