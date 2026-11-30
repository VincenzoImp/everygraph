---
id: zhang-2015-polymer
title: "NUMA-aware graph-structured analytics"
authors: Kaiyuan Zhang, Rong Chen, Haibo Chen
year: 2015
venue: PPoPP 2015, pp. 183–193
doi: 10.1145/2688500.2688507
record: crossref:10.1145/2688500.2688507
fulltext: https://ipads.sjtu.edu.cn/_media/publications/polymer-ppopp15.pdf (author copy, fetched by the coordinator into papers/found)
local: /home/tux/graphlab/papers/r8-scale/2015-zhang-polymer.pdf sha256:278ff9d952286361f0b7c5a85b6bf4720821aa6d605b3656a7713137e885fc96
code: https://github.com/realstolz/polymer (not cloned)
read: full
read_parts: [§1–8, Tables 1–6 (captions and text), Figs. 1–10]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: [malicevic-2017-multicore]
---
**Problem and contract.** In-memory, synchronous vertex-centric analytics (Ligra's
EdgeMap/VertexMap, push and pull) on multi-socket servers. Same results as Ligra; PageRank
pushes with atomic adds, so the sum order is not fixed.

**How it works.**
- *Microbenchmarks first* (§2.2, Figs. 3–4, 80-core Intel, 8 sockets, twisted hypercube):
  one hop costs about 2× local latency, two hops about 3×. Sequential remote reads have
  2.92–6.85× the bandwidth of random reads, local or remote (random local 720 MB/s,
  sequential two-hop 2,101 MB/s). Interleaved access is slower than one-hop remote access.
- *Placement by access pattern* (§4.2, Table 1): vertices are cut into one range per NUMA
  node, edges are balanced per node (vertex-cut style, §5). Topology is allocated by the
  threads of the owning node. Application data (ranks) is one contiguous virtual array
  whose physical pages lie on the owning nodes. Per-iteration runtime state (frontiers)
  is allocated per node behind a lock-free lookup tree.
- *Agents* (§4.3): each node holds immutable replicas of remote vertices' topology (edge
  start, degree), so a node runs the computation of its own edges for every source. Push
  mode turns global random writes into global sequential reads plus local random writes.
  Mutable vertex data is never replicated.
- Hierarchical user-level barrier (§5); adaptive bitmap/queue frontiers per node.

**Results, with their conditions.** 80-core Intel (8 × E7-8850, 128 GB per socket, no
hyper-threading); a 64-core AMD machine (8 memory nodes) for scaling. Algorithm time; the
first five iterations for PageRank, SpMV, BP (§6).
- PageRank on Twitter scales 12.1× from one to eight sockets (Intel) and 6.01× (AMD). At
  eight sockets it beats Ligra 2.84×, X-Stream 5.45× and Galois 2.19× (Fig. 7). On one
  socket it is equal to or slower than the others.
- Largest gains over Ligra on the synthetic powerlaw graph (18.9× PR, 17.3× SpMV, 3.80×
  BP), from load balance rather than placement (Table 3).
- Traversals (BFS, CC, SSSP) gain little: few active vertices per iteration (Table 3,
  Fig. 9).
- Memory: peak +< 30% over Ligra, 38.3% on roadUS; about 80% of the extra is agents
  (Table 5).
- Barrier: 6,182 µs pthread, 612 µs hierarchical, 8 µs user-level hierarchical at eight
  sockets (Fig. 10a).

**Limits.** Construction and partitioning time are not in the reported times;
`malicevic-2017-multicore` shows that end to end, NUMA-aware partitioning pays only for
long dense kernels on ≥ 4 nodes and hurts BFS. One real graph (Twitter) for the scaling
figures. 8-socket machines with two-hop topologies are rarer today than 2-socket servers;
the measured gains grow with socket count, so the 2-socket gain is the relevant number,
and Fig. 7 does not isolate it in the text. Atomic push sums are not deterministic.

**Takeaways for Everygraph.**
1. *The NUMA gain is real for dense iterative kernels on many sockets, and small for
   traversals.* This agrees with `malicevic-2017-multicore`; the two differ on whether
   the construction cost is paid back. Where: synthesis § 3. Conditions: ≥ 4 NUMA nodes,
   many iterations. Cost: a node-partitioned layout and a balanced edge cut. Alternative:
   interleave (the default proposed). Test: E5 (rented 2- and 4-socket servers).
2. *Contiguous virtual array, physical pages placed per owner* is the mechanism for
   state: no indirection in the kernel, placement by `mbind` per range. This fits the
   per-node array type with a placement property (synthesis § 3) and needs no change to
   kernel code.
3. *Per-node work split by source edges keeps our pull order.* Our pull sums each
   destination's list in a fixed lane order (D14). Polymer's push with atomics would
   break that; its placement does not need push. Use placement, not the push form.
4. *User-level hierarchical barriers* matter at many sockets (6 ms per pthread barrier
   at 8 sockets). Our pool's barrier cost on a multi-socket machine is unmeasured; E5
   should record it.

**Safe claims and do-not-claim.** Safe: "on an 8-socket Intel server, NUMA-aware placement
with topology replicas scaled PageRank on Twitter 12.1× from one to eight sockets and beat
Ligra by 2.84× (Zhang et al. 2015, Fig. 7), algorithm time only". Do not claim an
end-to-end gain, a gain on 2-socket machines, or a gain for BFS.

**Citation leads.** Gemini (OSDI 2016) and GraphGrind (ICS 2017), both NUMA-aware
successors (r2-kernels); Carrefour (ASPLOS 2013); Imitator (replication for fault
tolerance); Malicevic 2017 (the end-to-end critique).

**Decision proposed.** experiment (E5): placement by owner range for state as one
placement option of the per-node array type; no node-partitioned graph layout before E5.
