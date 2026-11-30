---
id: backstrom-2012-fourdegrees
title: "Four degrees of separation"
authors: Lars Backstrom, Paolo Boldi, Marco Rosa, Johan Ugander, Sebastiano Vigna
year: 2012
venue: ACM WebSci 2012 (read as arXiv 1111.4570)
doi: 10.1145/2380718.2380723
arxiv: 1111.4570
record: crossref:10.1145/2380718.2380723
fulltext: https://arxiv.org/abs/1111.4570
local: /home/tux/graphlab/papers/r8-scale/2012-backstrom-fourdegrees.pdf sha256:d6580859cf0a6130b247337e52e6c66f596149674d5cbfbb6758aab258b7187d
read: partial
read_parts: [abstract, §1, §4 (HyperANF, machine, compression, running), §5 results summary]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** The distance distribution of the whole 2011 Facebook graph
(about 721 M users, 69 B friendship links) with HyperANF (HyperLogLog counters).

**Results, with their conditions.** One 24-core machine with 72 GiB of RAM and 1 TiB of
disk (§4). The graph was compressed with WebGraph to 345 GB at 20 bits per arc (before
LLP reordering), accessed by memory mapping; counters stayed in RAM (about 27 GiB with 32
registers). One HyperANF run on the LLP-compressed graph took about 13.5 hours.

**Limits.** Approximate (HyperLogLog); 2011 hardware; one graph.

**Takeaways for Everygraph.** A 69 B-edge graph was analysed in the semi-external regime
on a machine close to ours (72 GiB, 24 cores), by mapping a compressed graph and keeping
O(n) counters in RAM. That is our design. It supports the claim that m9-14's host graph
and even page-graph analyses are a semi-external problem first, and that compression plus
locality-preserving order (LLP) carry the load. Where: m9-14 feasibility.

**Safe claims and do-not-claim.** Safe: "a 69 B-edge graph's distance distribution was
computed on one 24-core, 72 GiB machine with the graph memory-mapped (Backstrom et al.
2012, §4)". Do not claim exact distances.

**Citation leads.** HyperANF/HyperBall (r2-kernels); LLP (r5-storage).

**Decision proposed.** adopt (as evidence that semi-external scales to 10^10–10^11 edges
on one workstation-class machine).
