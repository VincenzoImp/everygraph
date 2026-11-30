---
id: maruf-2023-tpp
title: "TPP: Transparent page placement for CXL-enabled tiered-memory"
authors: Hasan Al Maruf, Hao Wang, Abhishek Dhanotia, Johannes Weiner, Niket Agarwal, Pallab Bhattacharya, Chris Petersen, Mosharaf Chowdhury, Shobhit Kanaujia, Prakash Chauhan
year: 2023
venue: ASPLOS 2023 (read as arXiv 2206.02878)
doi: 10.1145/3582016.3582063
arxiv: 2206.02878
record: arXiv:2206.02878
fulltext: https://arxiv.org/abs/2206.02878
local: /home/tux/graphlab/papers/r8-scale/2023-maruf-tpp.pdf sha256:514ecc2039e842f0d4638846e46b4ce10b9bc2e108d3004a7da4d38689a5899d
read: abstract
read_parts: [abstract, §1, results summary]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** Page placement between local DRAM and CXL-attached memory
(a CPU-less NUMA node) in the Linux kernel.

**Results (abstract, §1).** Meta fleet characterization; TPP keeps hot pages local and
demotes cold ones, with throughput within a few percent of all-local for their datacenter
workloads (it was merged into Linux).

**Takeaways for Everygraph.** On servers with CXL memory, the slow tier looks like a far
NUMA node. For us that is a placement choice like any other: per-node state with random
access belongs in local DRAM; the sequentially streamed adjacency tolerates the far tier.
No graph workload is measured here; nothing to build.

**Decision proposed.** monitor.
