---
id: nguyen-2021-parallelleiden
title: Leiden-Based Parallel Community Detection (BSc thesis; NetworKit ParallelLeiden)
authors: Fabian Nguyen (advisors M. Hamann, L. Gottesbüren)
year: 2021
venue: Bachelor thesis, Karlsruhe Institute of Technology
fulltext: (KIT thesis PDF, copy of the earlier review)
local: /home/tux/graphlab/papers/communities/2021-nguyen-parallel-leiden.pdf sha256:72a46aa3970f87548432e75687b0512115716f13fa073f9b28b8103dbe2456bd
code: github (Ngu), merged into NetworKit as ParallelLeiden (not read)
read: full
read_parts: [whole thesis: chapters 1–6, Algorithms 3.1–4.2, Figs. 5.1–5.12, Table 5.1]
retrieved: 2026-11-30
record: none (thesis; cited by gilbert-2026-pleiden as NetworKit Leiden)
cites: [staudt-2016-plm, traag-2019-leiden]
cited_by: []
area: r3-communities
---
**Problem and contract.** Parallelize Leiden in NetworKit: local moving with the active-node queue, and the refinement.

**How it works.** Local moving = PLM's asynchronous loop plus a shared, locked queue of active nodes fed in batches of 1,000 (CAS on an in-queue flag). Refinement = **greedy** (no random choice: "not implemented in leidenalg and no noticeable effect"), fully parallel with one lock per refined community, a re-check that the node is still a singleton, and accepted stale choices of target. Coarsening from NetworKit. Explicit shuffling only within per-thread parts.

**Results, with their conditions.** 2 × 64-core machine, 3 iterations, 5 runs: modularity "virtually identical" to igraph and leidenalg; orkut ranges 0.6813–0.6944 across runs and implementations. uk-2007 (3.3 G edges): total speedup 15.8 at 64 threads; refinement 28× at 128, local moving at most 12.5× at 32 and slower beyond (Table 5.1). **Order matters for time**: on europe-osm a pre-shuffled id order takes 5–20% longer, and in-code shuffling made it 53 s instead of 36 s; modularity unchanged.

**Limits.** One student thesis; no determinism; greedy refinement gives up Leiden's asymptotic guarantees (gilbert-2026 notes NetworKit's lack of the random join); locking limits scaling past 32 threads.

**Takeaways for Everygraph.** (1) In-RAM evidence that id locality saves time on road graphs even for the asynchronous algorithm — the same locality our sub-round rule destroys in the deterministic mode (§ 1.4 of the synthesis) [P]. (2) Our greedy deterministic refinement follows the same compromise as NetworKit (no random join); m4-01 already plans the seeded randomized merge. (3) Local moving stops scaling around 32 threads in both PLM and this code, so the ceiling is not unique to our design.

**Safe claims and do-not-claim.** Safe: "NetworKit's parallel Leiden uses greedy, lock-based refinement and scaled to 15.8× on uk-2007". Do not claim it is deterministic or that it keeps Leiden's asymptotic guarantees.

**Citation leads.** Verweij 2020 MSc (lock-free parallel Leiden; pending); Hamann 2021 PhD "Scalable Community Detection" (KIT, DOI 10.5445/IR/1000133317, in the citation graph).

**Decision proposed.** adopt as evidence for locality (E1 road arm) and for the randomized-refinement item of m4-01.
