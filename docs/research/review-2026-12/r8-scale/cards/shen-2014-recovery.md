---
id: shen-2014-recovery
title: "Fast failure recovery in distributed graph processing systems"
authors: Yanyan Shen, Gang Chen, H. V. Jagadish, Wei Lu, Beng Chin Ooi, Bogdan Marius Tudor
year: 2014
venue: PVLDB 8(4):437–448, 2014
doi: 10.14778/2735496.2735506
record: crossref:10.14778/2735496.2735506
fulltext: https://www.vldb.org/pvldb/vol8/p437-shen.pdf
local: /home/tux/graphlab/papers/r8-scale/2014-shen-recovery.pdf sha256:df6eae4139d46564eb1da0ac27e24a981f6276cc34f25a11451c5855f15b6826
read: abstract
read_parts: [abstract, §1]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** Recover a failed worker in a Pregel-like cluster without rolling
back all workers.

**How it works (abstract, §1).** Checkpoints plus logged messages; only the failed
partitions are recomputed, and their work is spread over healthy nodes in parallel.

**Takeaways for Everygraph.** Cluster-specific (partial rollback across machines). On one
machine a failure is a crash of the whole process, so the relevant part is only "replay
from the last checkpoint with logged inputs", which m9-18's sub-phase checkpoints already
cover.

**Decision proposed.** reject (no transferable technique beyond checkpoints and logs for a
single process).
