---
id: niu-2026-convergent-louvain
title: Parallel Louvain Algorithms with Convergence Guarantee
authors: Jason Niu, M. Yusuf Özkaya, Ahmet Erdem Sarıyüce, Ümit V. Çatalyürek
year: 2026
venue: IPDPS 2026, pp. 73–86
doi: 10.1109/IPDPS65963.2026.00019
fulltext: none (closed; Semantic Scholar openAccessPdf CLOSED)
code: none read here
read: abstract
read_parts: [abstract from Semantic Scholar API]
retrieved: 2026-11-30
record: semantic scholar 28b5ded28f12628fb89af55fbca3f7e35930639e; dblp conf/ipps/NiuOSC26
cites: []
cited_by: []
area: r3-communities
---
**Problem and contract.** Parallel Louvain implementations lack convergence guarantees and use stale modularity data.

**How it works (abstract).** Two local-move schemes with provable convergence: distance-2 community colouring (exact but costly) and "community versioning" (version numbers enforce consistency). OpenMP.

**Results (abstract).** Versioning matches state-of-the-art speed and modularity on large real graphs. No numbers read.

**Takeaways for Everygraph.** Relevant to the coarse-level oscillation found in m1-04 (levels ending at the iteration cap): a convergence-guaranteed schedule may be the principled fix. Whether versioning is deterministic is unknown. The text is needed before any decision; listed in missing.md.

**Safe claims and do-not-claim.** Safe: "Niu et al. claim the first parallel Louvain with provable convergence". Do not claim anything about its cost or determinism.

**Citation leads.** qie-2022-isolatesets (distance-2 sets); cordasco-2011-semisync.

**Decision proposed.** read in full when the owner obtains the text (missing.md).
