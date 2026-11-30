---
id: yu-2021-dfograph
title: "DFOGraph: An I/O- and communication-efficient system for distributed fully-out-of-core graph processing"
authors: Jiping Yu, Wei Qin, Xiaowei Zhu, Zhenbo Sun, Jianqiang Huang, Xiaohan Li, Wenguang Chen
year: 2021
venue: PPoPP 2021 (read as arXiv v1)
doi: 10.1145/3437801.3441622
arxiv: 2101.06911
record: arXiv:2101.06911
fulltext: https://arxiv.org/abs/2101.06911
local: /home/tux/graphlab/papers/r8-scale/2021-yu-dfograph.pdf sha256:312ae50383b22ab333ba2dbe2462e5526bc01c7005f9e9d7431122558d740156
code: none checked
read: full
read_parts: [abstract, §1–7, Tables 1–7 (captions and text; cell values not extracted), Figs. 1–6; full read 2026-11-30 (continuation round)]
retrieved: 2026-11-30
area: r8-scale
cites: [kumar-2016-gstore]
cited_by: []
---
**Problem and contract.** Distributed and single-machine graph processing where neither
edges nor vertex data fit in memory (fully out of core), with NVMe SSDs.

**How it works.** Push-mode vertex programs. Vertices are cut into column batches per
node; an active source pushes messages that are filtered and buffered per destination
batch, then applied batch by batch. Sparse edge chunks use DCSR (doubly-compressed rows)
to avoid per-vertex offsets in near-empty chunks. Each batch applies its messages on one
thread, in a fixed order of source nodes (§4, "Data contention").

**How messages are sized.** A message is one per active source and destination
partition, filtered so that a node receives only sources with an edge into it, then
dispatched to the destination batches that need it (push or pull dispatching, chosen by
cost, §4.3). So the spill is per distinct (source, destination batch) pair, not per edge;
the apply step reads the batch's edges. Pull mode is rejected out of core: it doubles the
working set and its random external reads cost more than push synchronisation (§2.1).
Batch size: vertex data of one batch × T threads < half the memory (§2.2); the best was
2T–4T batches per node (Fig. 6).

**Checkpointing.** With checkpoints on, vertex-array blocks are never overwritten: each
`Process` call writes new blocks and keeps the latest location per batch, with reference
counts for 1–2 old versions. A failure loses at most one call. The authors state that this
adds no I/O, because an out-of-core system writes the batch anyway (§3.2, Fig. 4).

**Results, with their conditions.** AWS i3en.3xlarge: 12 threads, 93.2 GB RAM, one NVMe
at 2 GB/s, 25 Gbps (§5).
- *mmap thrashes even at a small overshoot.* KRON-34 (17.2 B vertices, 68.7 B edges), four
  nodes, vertex data 128 GB against 96 GB of memory: without batching (vertex arrays
  memory-mapped, atomics) one PageRank iteration did not finish in 6 hours; with batching
  it took 23 minutes (> 15.48×). With enough memory, batching cost 8% (§5.4, Table 6).
- One machine: > 2.52× GridGraph and 1.06× FlashGraph (geometric means, Table 4);
  uk-2014 PageRank 1.95× GridGraph and 1.54× FlashGraph; uk-2014 BFS 0.64× FlashGraph
  (full active-bitmap scans). GridGraph finished only PageRank on uk-2014 (~2,500
  iterations needed for the others). FlashGraph failed to preprocess uk-2014 in 93 GB and
  hung on some runs.
- Eight nodes: 21% of Gemini's speed where Gemini fits; KRON-38 (2 TB vertex data, 746 GB
  aggregate memory) one PageRank iteration in 7.36 h after 6.51 h of preprocessing; Chaos
  did not finish in 24 h (§5.2).

**Limits.** Push only; full bitmap scans hurt sparse frontiers; slower than in-memory
systems when the data fits; ~3,000 lines of C++, no code released that we checked.
Single-machine numbers come from one instance with one NVMe.

**Takeaways for Everygraph.**
1. *Explicit batching, not mmap, is the fully external mechanism.* A 1.33× overshoot of
   memory turned one iteration from 23 minutes into more than 6 hours. This is the same
   failure as our L6 (Mapped regime without a thrash guard). Where: M3-30 thrash guard
   (#296), the m9-07 note. Test: our Mapped PageRank on a directed graph whose state is
   1.3× the `MemoryMax`, against the streamed regime.
2. *Spill sized per (source, destination batch) pair.* The fair spill cost for m9-07 is
   the pair count p, not m (synthesis § 2; E3 measures p).
3. *Copy-on-write state blocks give resume for free in an external regime.* Where: m9-18
   and the resume classes of synthesis § 6. Conditions: only when the state is written
   per batch anyway; in RAM a snapshot still costs n·w bytes.
4. *Sparse chunks need doubly compressed offsets* (DCSR when |V_src|/|E| > 32, §4.1).
5. A single thread per destination batch with a fixed source order gives a deterministic
   apply order for free (§4, "Data contention").

**Safe claims and do-not-claim.** Safe: "with vertex data 1.33× the memory, memory-mapped vertex arrays did not finish one PageRank iteration in 6 hours, while batching took 23 minutes (Yu et al. 2021, Table 6)". Do not claim the ratios as single-machine results on our hardware; most are four- or eight-node runs.

**Citation leads.** Chaos (SOSP 2015), HybridGraph, GraM; TurboGraph++ (SIGMOD 2018,
missing).

**Decision proposed.** adopt (batching over mmap as the fully external mechanism; copy-on-write state blocks for resume in that regime); monitor the rest.
