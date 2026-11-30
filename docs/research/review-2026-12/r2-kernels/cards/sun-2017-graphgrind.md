---
id: sun-2017-graphgrind
title: GraphGrind: Addressing Load Imbalance of Graph Partitioning (ICS'17) and Accelerating Graph Analytics by Utilising the Memory Locality of Graph Partitioning (ICPP'17)
authors: Jiawen Sun, Hans Vandierendonck, Dimitrios S. Nikolopoulos
year: 2017
venue: ICS 2017; ICPP 2017
doi: 10.1145/3079079.3079097; 10.1109/ICPP.2017.27
record: crossref:10.1145/3079079.3079097
fulltext: https://pureadmin.qub.ac.uk/ws/files/132632845/postprint_ics.pdf; https://pureadmin.qub.ac.uk/ws/files/132633020/postprint_icpp.pdf
local: /home/tux/graphlab/papers/r2-kernels/2017-sun-graphgrind.pdf sha256:3c9b554551f5dc41981a0aca29570598470d115fb16c3ed62a3bdfecb94512e5; /home/tux/graphlab/papers/r2-kernels/2017-sun-locality.pdf sha256:51a379bcaf0e723e84de6c227a934eac4fb8c412fffd552d36115f1540e8b5ca
code: https://github.com/hvdieren/graphgrind @ ba8489575b28c903a6c6d22f91dcad9dd5de819c (MIT); https://github.com/Jaiwen/GraphGrind @ 50997613d820576b5c6f7c27cec14fbbecd773b6 (MIT)
read: full
read_parts: [ICS §I–V, Tables III–IV; ICPP §I–IV, Tables I–II, Figs. 8–9; code app/PageRank.C 28–151, ligra-numa.h 802–866 and 940–1000, graph-numa.h 220–223, 482–489, 640–680] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [shun-2013-ligra]
cited_by: []
---
**Problem and contract.** A NUMA-aware Ligra derivative; PageRank as 10 f64 power iterations.

**How it works.** ICS: 4 destination partitions (one per NUMA node), edge-balanced, three graph copies. ICPP: dense frontiers use a COO cut into 384 destination ranges, Hilbert-sorted inside each, one thread per partition with no atomics (ligra-numa.h 802–866). COO entries are 16 B with the default 64-bit build. The PageRank kernel divides by the degree per edge (PageRank.C:56).

**Results, with their conditions.** 4-socket Xeon E7-4860 v2 (48 cores), Friendster with 125 M ids and 1.81 B directed edges. ICS Table IV, 10 iterations: GraphGrind 38.2 s, Polymer 41.8, Ligra 43.3, Galois 61.2; orkut 1.596 s. ICPP Fig. 9 (read off): about 30 s against about 50 s for Ligra. Fig. 8: LLC misses per kilo-instruction 29.0 at 4 partitions, 15.1 at 384.

**Limits.** A weak kernel and baselines (Ligra, Polymer). For scale: our orkut f64 20 iterations take 0.505 s (official R file) against their 1.596 s for 10 (other machine).

**Takeaways for Everygraph.** Destination partitions do not localize the source reads; the gain comes from Hilbert order, which breaks per-node lists and would need a new codec. Deterministic if partitions are fixed, but in a different order from ours.

**Safe claims and do-not-claim.** Do not claim GraphGrind as a fast PageRank reference: its own kernel and baselines are weak.

**Citation leads.** Graptor (Vandierendonck, ICS'20); iHTL (koohi-2021-ihtl); LaganLighter.

**Decision proposed.** reject.
