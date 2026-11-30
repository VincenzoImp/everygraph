---
id: hamann-2018-dslm
title: Distributed Graph Clustering using Modularity and Map Equation
authors: Michael Hamann, Ben Strasser, Dorothea Wagner, Tim Zeitz
year: 2018
venue: Euro-Par 2018
doi: 10.1007/978-3-319-96983-1_50
arxiv: 1710.09605
fulltext: https://arxiv.org/abs/1710.09605
local: /home/tux/graphlab/papers/communities/2018-hamann-distributed-dslm.pdf sha256:1e3a3c8dc9c9aeee7ed249b88d711095f87891250c06df3bc68cdef5e08bf18f
code: https://github.com/kit-algo/distributed_clustering_thrill (not read)
read: full
read_parts: [whole body: §1–§5, Fig. 1–3, Tables 1–3]
retrieved: 2026-11-30
record: openalex W2887897489
cites: [staudt-2016-plm, rosvall-2011-hierinfomap]
cited_by: [gottesburen-2022-detmtkahypar, chhabra-2025-clustre]
area: r3-communities
---
**Problem and contract.** Louvain-style modularity and map-equation clustering on graphs
that do not fit one machine. Distributed (Thrill), randomized by a global seed.

**How it works.** Synchronous local moving (§3.1): a global hash of (node id, completed
rounds, seed) maps each node to one of a few sub-rounds. In a sub-round, active nodes move
against the clustering of the previous sub-round. A sub-round is a dataflow over two
distributed arrays sorted by node id (graph, clustering): zip, aggregate by cluster, emit
bids, aggregate by node, zip. So **every sub-round is a full sort-and-scan pass over the
graph**, and no step does random access. Thrill can spill to local SSD (§3, l. 151). Four
sub-rounds; "Using less results in problems with the convergence. Using more does not
significantly improve quality but increases running time" (§4). At most 8 rounds per
level. Preprocessing removes degree-zero nodes, compacts ids and randomizes the order.

**Results, with their conditions.** 2×14-core Xeon E5-2660 v4 hosts, 128 GiB, 16 threads
per host, 10 seeds. Table 2, modularity: Friendster Louvain 0.622, PLM 0.627, DSLM-Mod
0.616; LiveJournal 0.752 / 0.752 / 0.749. Infomap, directed Infomap and RelaxMap: "oom" on
Friendster and uk-2007-05 (Table 1–2). §4.2: synchronous moves avoid the high-degree
"accumulation" seen in sequential local moving on LFR graphs.

**Limits.** Distributed; times not comparable with one machine. Quality is a mean of 10
seeds; no stability across thread or host counts is claimed. The 4-sub-round count is
tuned for a sort-based pass, where each sub-round costs a whole graph pass.

**Takeaways for Everygraph.**
- The I/O shape of synchronous local moving is a choice. DSLM pays one full graph pass
  per sub-round (fully external: state is not in RAM either). In a semi-external design
  (state in RAM), a sub-round only needs the lists of its own nodes, so the whole sweep can
  cost one store read if a sub-round's nodes are contiguous in storage. Where: the design
  note of this area (`synthesis.md` § 2).
- A fully external Leiden (state not in RAM, r8-scale) would look like DSLM: few sub-rounds,
  each a sort-based pass. Cost: about 4 graph passes per sweep. Test: none now (defer to r8).
- The Infomap "oom" is from 2018 code on 128 GiB hosts; it is evidence for scale, not for
  today's Infomap memory use.

**Safe claims and do-not-claim.** Safe: "DSLM uses four hashed sub-rounds; fewer do not converge (§4)"; "Friendster PLM 0.627, Louvain 0.622, DSLM-Mod 0.616 (Table 2, mean of 10 seeds)". Do not claim DSLM is deterministic across host counts: not stated.

**Citation leads.** Thrill (external-memory dataflow); Hamann's thesis; Zeitz's distributed Leiden follow-ups; uk-2007-05 results; the preliminary sub-round study [24] of the paper.

**Decision proposed.** monitor (as the reference for a fully external design); use its
evidence on sub-round counts in the I/O design note.

**Full read (round 2, 2026-11-30).** Whole body read. Details that matter: DSLM uses 4 sub-rounds and at most 8 rounds per
level; fewer gave convergence problems. Its preprocessing **randomizes the node order**
"to be independent of input order and to improve load balancing", which removes any
locality, as option E does. Modularity (Table 2, 10 seeds): LiveJournal DSLM-Mod 0.749
vs PLM 0.752; Orkut 0.658 vs 0.666; Friendster 0.616 vs 0.627 (Louvain 0.622). On LFR,
synchronous first-level moving avoided the high-degree "accumulation" of sequential
local moving and recovered the ground truth better; after contraction it merged true
clusters (resolution limit). Seed-to-seed ARI of modularity optimizers is low on social
graphs (Table 3: e.g. Orkut 0.63–0.66 for PLM and Louvain), high on web graphs (≈ 0.99).
Infomap and RelaxMap ran out of 128 GB on Friendster and uk-2007.
