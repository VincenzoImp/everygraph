---
id: boldi-2020-swhgraph
title: "Ultra-large-scale repository analysis via graph compression"
authors: Paolo Boldi, Antoine Pietri, Sebastiano Vigna, Stefano Zacchiroli
year: 2020
venue: SANER 2020, pp. 184–194
doi: 10.1109/SANER48275.2020.9054827
record: crossref:10.1109/saner48275.2020.9054827
fulltext: https://upsilon.cc/~zack/research/publications/saner-2020-swh-graph.pdf (author copy)
local: /home/tux/graphlab/papers/r8-scale/2020-boldi-swhgraph.pdf sha256:9142fd2f43ea09481f47de9a4eab690dec513b8f3d085d7c22789f72d530e83d
code: https://gitlab.softwareheritage.org/swh/devel/swh-graph (not cloned; docs behind an anti-bot wall)
read: full
read_parts: [§I–VII, Table I (corpus as a graph), compression pipeline (MPH, BFS order, permute, transpose), timing and lookup results]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** Load the whole Software Heritage archive graph (a Merkle DAG of
origins, snapshots, releases, revisions, directories and contents) on one commodity
machine, for traversals and analyses.

**How it works.** WebGraph BV compression. Pipeline: minimal perfect hash of the node
labels (SWHIDs) to 0..N−1; a first BV graph; a BFS order from origins; permutation;
transposed graph. Node types kept in a 3-bit-per-node array. Metadata stays on disk.

**Results, with their conditions.** 2018 snapshot: about 12 B nodes (Table I: 5.5 B
contents, 4.9 B directories, 1.1 B revisions, 88 M origins …). The compressed forward
graph loads in about 94 GiB of RAM at 4.9 bits per arc (§I). A full single-thread visit
takes less than 2 hours (almost 2 M nodes/s); successor lookup costs about 80 ns per arc.

**Limits.** A 2018 snapshot; the archive has grown about 3× in nodes since (see
swh-2024-graph). BV decode is slow sequentially (our D5 measured 5–22× slower than our
codec on decode).

**Takeaways for Everygraph.**
1. *Software Heritage is the real graph above 2^32 nodes for m9-07.* It is a DAG with 6
   node kinds and a very skewed structure; WCC and PageRank on it are meaningful
   workloads. Getting it means downloading BV files and converting through the optional
   webgraph-rs feature (D5). Disk: hundreds of GiB compressed (2024 export, below).
   Where: m9-07 acceptance graph choice. Cost: download time and conversion; no licence
   cost (check the dataset terms before use).
2. *Their RAM target is our semi-external target.* ~100 GiB for 25 B nodes and 350 B arcs
   both directions (Di Cosmo and Zacchiroli 2023) means the O(n) state, not the arcs,
   dominates: 39 B nodes × 4 B = 156 GB for one u32 array (arithmetic). Above 2^32 nodes
   with u64 state, PageRank f64 needs about 39 B × 32 B ≈ 1.25 TB (arithmetic): fully
   external or a 2 TB server.

**Safe claims and do-not-claim.** Safe: "the 2018 Software Heritage graph, about 12 B
nodes, loaded in about 94 GiB at 4.9 bits/arc (Boldi et al. 2020, §I)". Do not claim
current sizes from this paper.

**Citation leads.** Pietri et al. MSR 2019/2020 (dataset); Di Cosmo and Zacchiroli 2023
(ecosystem chapter); swh-graph documentation; webgraph-rs (Fontana et al. 2024, r5-storage
card webgraph-rs-2026).

**Decision proposed.** adopt (Software Heritage as the m9-07 real graph candidate, beside a
seeded synthetic graph).
