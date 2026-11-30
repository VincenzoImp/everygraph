---
id: kim-2022-blaze
title: "Blaze: Fast Graph Processing on Fast SSDs"
authors: Juno Kim, Steven Swanson
year: 2022
venue: SC 2022
doi: 10.1109/SC41404.2022.00049
fulltext: Juno Kim's dissertation (UCSD), Blaze chapter (earlier review)
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/kim-dissertation-blaze.pdf sha256:8ac3ecff30a4b4c05fe0126235a32487a41936969931ee1847383d166672f118
code: https://github.com/NVSL/blaze (no licence file, per the earlier review)
record: S2:5260729df0136607caf81dff33bd94ee7654bebb
read: secondary
read_parts: [table of contents of the dissertation spot-read here (§ 5.3.1 online binning); the earlier review read the chapter and `AsyncIo.h`]
retrieved: 2026-11-30
area: r1-ooc
cites: [zheng-2015-flashgraph]
cited_by: [chen-2025-acgraph]
---
**Problem and contract.** Semi-external graph processing that keeps fast NVMe SSDs busy.

**How it works.** CSR striped over SSDs in 4 KiB pages; one I/O thread per SSD with kernel
asynchronous I/O and direct reads (`AsyncIo.h`); scatter threads fill concurrent bins by
destination ("online binning", § 5.3.1), gather threads drain full bins.

**Results, with their conditions.** Earlier review: 2.4 GB/s average on BFS (as measured
in ACGraph's Fig. 3). Not re-read.

**Limits.** The order in which a destination's values are added depends on the schedule, so
float sums are not reproducible (earlier review correction of memory-bounded I.5). No licence.

**Takeaways for Everygraph.** Dedicated I/O threads with direct reads, decoupled from the
compute threads: the overlap of synthesis H2. Binning is a different matter (#22).

**Safe claims and do-not-claim.**
- Safe: Blaze reads with direct asynchronous I/O from dedicated I/O threads and bins updates
  online.
- Do not claim: deterministic push reductions from Blaze.

**Citation leads.** FlashGraph; Graphene; propagation blocking (Beamer'17); ACGraph.

**Decision proposed.** monitor; its I/O pattern is evidence for H2.
