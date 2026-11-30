---
id: sparx-2026
title: sparx (sparx-graph), memory-mapped static sparse-graph analytics in Rust
authors: alexfaisca
year: 2026
venue: software
code: https://github.com/alexfaisca/sparx (Apache-2.0; not cloned; commit not recorded)
fulltext: https://github.com/alexfaisca/sparx (README, fetched 2026-11-30)
record: none (software)
read: abstract
read_parts: [README via a fetch tool]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
**Problem and contract.** A Rust library with PyO3 bindings: memory-mapped graph store,
working memory "in RAM or spilled to disk under a policy (`auto`, `ram`, `disk`)", with
results claimed "the same bit for bit" across memory policies. Broad catalog: k-core and
k-truss, Louvain/Leiden (GVE variants), label propagation, spectral clustering, Brandes
and KADABRA betweenness, HyperBall, PageRank, BFS, Dijkstra, Δ-stepping, A* with
landmarks, components, biconnectivity.

**Results.** README only: NetworKit 11.3 comparison on a 32-vCPU Xeon E5-2670 guest, ten
graphs up to about 148-199 M edges; the table is mostly a chart; NetworKit wins on small
graphs and some PageRank cases. One maintainer, 1 star.

**Takeaways.** The nearest project to ours in intent (Rust, mmap, memory policy that does
not change results, thread-count independence for some kernels). Its scale is below
ours and nothing is verified. Worth one code read (queue: pending) to see its memory
policy and its determinism tests.

**Safe claims and do-not-claim.** Safe: "sparx claims bit-identical results across its
memory policies (README)". Do not claim any of its numbers.

**Citation leads.** GGCAT input; GVE-Leiden; KADABRA.

**Decision proposed.** monitor; code read pending.
