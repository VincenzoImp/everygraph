---
id: wang-2026-bwgraph
title: "Bw-Graph: An Efficient Graph Storage System Harmonizing Topology-Aware Tree with Paged CSR"
authors: Songyao Wang, Chaokun Wang, Zecheng Li, Aoqi Zhang
year: 2026
venue: Proc. ACM Manag. Data 4(3) (SIGMOD 2026), Article 148
doi: 10.1145/3802025
record: crossref:10.1145/3802025
fulltext: owner download 2026-11-30 (ACM DL; the paper is CC BY-NC-ND 4.0)
local: /home/tux/graphlab/papers/r9-dynamic/2026-wang-bwgraph.pdf sha256:357eac1637315f72361d71cb609190f0933d1ee535cd3023ab3e3208bb196ea1
code: https://github.com/yaoyaowong/Bw-Graph (not read; licence not checked)
read: partial
read_parts: [§1–§3, §4.2 (weight-constrained partitioning, Alg. 1), §7 (all experiments, Tables 2–3, Figs. 9–17), §8; §4.3–§6 (index, SMOs, MVCC) skimmed]
retrieved: 2026-11-30
area: r9-dynamic
cites: [macko-2015-llama, zhu-2020-livegraph, yu-2024-lsmgraph]
cited_by: []
---
**Problem and contract.** A disk-resident transactional graph store (snapshot isolation,
WAL) that also runs whole-graph analytics, with vertex and edge insertions and
deletions.

**How it works.** (§3–§4.) A Bw-tree-like index whose leaves are CSR pages. Updates go
to append-only Δ pages chained to each CSR page in an in-memory mapping table;
consolidation merges a chain into its page when it passes a length threshold, and an
overfull page is split along a low-cut partition. Page contents are chosen by a
*weight-constrained partition*: KaMinPar coarse blocks, then Gorder inside each block,
then sequential packing into pages of bounded weight (Alg. 1); upper tree levels
partition the page graph again. A multi-version vertex index keeps readers unblocked
during splits. Degree-stratified compression for hub and regular vertices.

**Results, with their conditions.** Xeon E5-2630 2.2 GHz, 256 GB, buffer pool = half the
dataset, one disk; seven graphs up to UK-2007 (3.7 B edges) (§7.1). Workload: load 80%,
insert 20%, delete 10%.
- Update throughput: 745K ops/s on UK, 19× Aster (LSM-based); 16.8× lower neighbour-scan
  latency than LLAMA on DG (Fig. 9).
- Analytics: WCC on UK in 19.3 s against GridGraph's 122 s (Fig. 11). Thread counts and
  GridGraph's memory setting are not stated in the parts read.
- Ablation (Fig. 17c, YT): topology-aware page packing against ID-order packing cut CDLP
  from 3.8 s to 0.43 s (8.8×). Modularity of synthetic inputs from 0.3 to 0.8 changed
  WCC time by 3.2% (Fig. 17b).
- Disk footprint: 27 MB on RN against LLAMA's 28.5 MB (Table 3).

**Limits.** Most baselines are databases (Neo4j, Kuzu, LiveGraph) or LSM stores; the
GridGraph comparison does not say it gave GridGraph the same memory. The ablation is one
small graph. The partitioning cost at build time is not reported in the parts read.

**Takeaways for Everygraph.**
- *Topology-aware placement of runs pays most for label-propagation-like kernels.* An
  8.8× CDLP gain from packing by KaMinPar + Gorder rather than by id supports doing the
  locality reorder once at build time and keeping it across merges (r2/r5 own the
  reorder decision; r9's point is that merges must not undo it). Where: m9-04 merge
  text ("a merge keeps the run's node order"). Cost: text. Test: run a kernel on a
  merged file and on a rebuilt one; same order, same time.
- *Δ chains per page are a single-edge-latency design.* Everygraph sells batch appends,
  not transactions; reject the page-delta structure.

**Safe claims and do-not-claim.** Safe: "packing pages by a locality partition instead of
by id cut CDLP time 8.8× on one graph in Bw-Graph (SIGMOD 2026, Fig. 17c)." Do not claim
it beats GridGraph under equal memory.

**Citation leads.** Aster (Poly-LSM); BG3 (Bw-tree graph store); DGraph (SCC-ordered
storage).

**Decision proposed.** reject the structure; monitor the placement result.
