---
id: shun-2015-triangles
title: Multicore Triangle Computations Without Tuning
authors: Julian Shun, Kanat Tangwongsan
year: 2015
venue: ICDE 2015
doi: 10.1109/ICDE.2015.7113280
record: crossref:10.1109/ICDE.2015.7113280
local: /home/tux/graphlab/papers/kernels/2015-shun-triangles.pdf sha256:835b55f1edcc249c108a67f2069607c4b8c1ae043db3854f2c9a5f83debf2a7b
read: full
read_parts: [§I–IX, Tables I–VI, Figs. 3–5] (delegated to the triangles reader)
retrieved: 2026-11-30
area: r2-kernels
cites: [hu-2013-mgt]
cited_by: [koohi-2022-lotus, jamshidi-2020-peregrine, chen-2021-sandslash, besta-2021-graphminesuite]
---
**Problem and contract.** Exact global, local and directed triangle counts, clustering coefficients and transitivity in RAM; an approximate colouring variant.

**How it works.** Rank by degree (ties by id); A⁺(v) = higher-ranked neighbours; for each v and w ∈ A⁺(v) add |A⁺(v) ∩ A⁺(w)|. TC-Merge O(E^{3/2}) work and O(E + E^{3/2}/B) cache misses; TC-Hash O(αE) work but O(αE) misses. Local counts by atomic adds.

**Results, with their conditions.** 4 × E7-8870 (40 cores, 80 HT), median of 3, ranking included (Table III): orkut 1.92 s, com-LJ 0.389, Twitter 55.9, Yahoo (6.4 B) 77.7. Merge beats hash 1.3–2.5× at all thread counts (same work, 1.6× the L3 misses for hash, Table V). Table II counts: com-LJ 177,820,130, orkut 627,584,181 triangles.

**Limits.** In RAM with both directions; GAP and GBBS not compared; 2015 hardware.

**Takeaways for Everygraph.** The published basis of #51's forward + merge design. Integer counts make atomic adds order-free; coefficients are computed per node from integers. Table II verifies #51's acceptance counts for lj and orkut (our official validation also has orkut 627,584,181).

**Safe claims and do-not-claim.** Safe: "merge-based forward counting ran orkut in 1.92 s on 40 cores (2015)." Not a ratio against our times.

**Citation leads.** Latapy 2008; Ortmann–Brandes 2014; Pagh–Silvestri PODS'14.

**Decision proposed.** adopt as the in-RAM design of #51.
