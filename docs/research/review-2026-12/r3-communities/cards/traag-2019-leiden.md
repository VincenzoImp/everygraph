---
id: traag-2019-leiden
title: From Louvain to Leiden: guaranteeing well-connected communities
authors: V. A. Traag, L. Waltman, N. J. van Eck
year: 2019
venue: Scientific Reports 9:5233
doi: 10.1038/s41598-019-41695-z
arxiv: 1810.08473
fulltext: (the copy at local)
local: /home/tux/graphlab/papers/communities/2019-traag-leiden.pdf sha256:49d6a4d5092f68ef7a43fabb1975364a114ec76d21d2ef9ce738007f003ee58a
code: none read here
read: secondary
read_parts: [read in full by a helper of the first review (sota-communities.md § 1, 'full (A)'); not re-read here]
retrieved: 2026-11-30
record: openalex W2897249806
cites: [traag-2011-cpm, fortunato-2007-resolution]
cited_by: [gilbert-2026-pleiden, sahu-2024-gveleiden, tabatabaee-2025-fastensemble, park-2024-wellconnected]
area: r3-communities
---
**Problem and contract.** Louvain can give badly connected and disconnected communities. Leiden adds a refinement phase (random, θ-controlled merges of singletons inside each community, only into well-connected sets) and aggregates the refined partition, keeping the unrefined one as the start of the next level. Guarantees: γ-connected communities per iteration; uniform γ-density and subset optimality asymptotically, which need the randomized refinement (earlier review, § IV, App. D).
**Results (earlier review).** LiveJournal best of 10 × 10 iterations: Leiden 0.7739, Louvain 0.7653 (their machine).
**Takeaways for Everygraph.** The guarantees hold for any refinement with the same support as LeidenR, which is why pLeidenR (gilbert-2026-pleiden) is a valid deterministic refinement. Our greedy refinement forfeits the asymptotic guarantees (earlier review challenge 8).
**Safe claims and do-not-claim.** Safe: "Leiden guarantees connected communities". Do not claim our greedy-refinement mode has Leiden's asymptotic guarantees.
**Citation leads.** gilbert-2026-pleiden (Theorem 1); leidenalg.
**Decision proposed.** adopt (already the base).
