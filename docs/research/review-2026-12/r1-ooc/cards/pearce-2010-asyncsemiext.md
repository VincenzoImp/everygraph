---
id: pearce-2010-asyncsemiext
title: "Multithreaded Asynchronous Graph Traversal for In-Memory and Semi-External Memory"
authors: Roger Pearce, Maya Gokhale, Nancy M. Amato
year: 2010
venue: SC 2010
doi: 10.1109/SC.2010.34
fulltext: https://parasol.tamu.edu/publications/download.php?file_id=686 (host down on 2026-11-30; read from the Wayback Machine copy of that URL)
local: /home/tux/graphlab/papers/r1-ooc/2010-pearce-asyncsemiext.pdf sha256:7bdf5ad581c719cb4f4329c3a30ff5f70c69219f84b056e2fde1f9b17794f5f7
code: HavoqGT (LLNL) is the later code base; not read
record: S2:400c8f6d1bc0284b887f3f6412e07f9be70650f8; Crossref 10.1109/sc.2010.34
read: full
read_parts: [all 11 pages: §§ I–VII, Figs. 1–7, Table I; figure values only where the text states them]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: [zheng-2015-flashgraph, lee-2019-basc]
---
**Problem and contract.** BFS, SSSP and connected components on graphs whose vertex state
fits in memory but whose edges do not (the paper's definition of semi-external memory),
on multi-core CPUs and NAND flash.

**How it works.** Asynchronous label-correcting traversal: one prioritized visitor queue
per thread, the queue chosen by a hash of the vertex, so a visitor owns its vertex and needs
no vertex lock (§ III-A). No barrier between levels; a vertex may be visited more than
once. In the semi-external version the queues are also sorted by vertex id as a secondary
key, so reads of adjacent CSR lists come close together (§ IV-C). Reads use "explicit POSIX
standard I/O" from a custom file-based CSR (§ IV-C). I/O concurrency comes from **thread
oversubscription**: up to 512 threads on 16 cores (§ IV-A); Fig. 1 shows random reads per
second rising with the number of threads issuing reads on all three flash setups.

**Results, with their conditions.** 16-core AMD Opteron 8356; in memory on a 256 GB node,
semi-external on the same node type with 16 GB and three RAID-0 flash setups (4× FusionIO,
about 200 k random reads/s; 4× Intel X25-M, about 60 k; 4× Corsair, about 30 k). RMAT
graphs of 2^25–2^30 vertices (9–136 GB on flash) and five web graphs. In memory, the
asynchronous BFS is 1.6–1.8× MTGL and 2.3–5.3× SNAP; CC 2.8–13× MTGL (§ V-C). Semi-external
BFS and CC on the FusionIO and Intel setups are faster than **serial** in-memory BGL; the
slowest SSD is comparable to it (§ V-D, Fig. 7). In every in-memory test, 512 threads beat
16 threads on 16 cores.

**Limits.** The semi-external baseline is a single-threaded in-memory library (BGL), not a
parallel in-memory run: the paper gives no ratio of semi-external to parallel in-memory
time. Asynchronous order makes the visit count, and for CC the work, depend on timing; the
final labels are unique (minimum label, shortest distance), the work is not.

**Takeaways for Everygraph.**
- The earliest evidence in this area that **threads above cores** hide flash latency for
  a traversal: the same lever as H2 (synthesis § 1.3) and P2. Where: #46, P2.
- Sorting the frontier by vertex id before reading is our block order already (ascending
  blocks, ADR 0012); it is not new for us.
- Asynchronous traversal is safe for results only where the fixpoint is unique (BFS
  levels, CC minimum labels); it does not fit PageRank or Leiden (D14).

**Safe claims and do-not-claim.**
- Safe: on their 16-core machine, oversubscribing to 512 threads was faster than 16 threads
  in every in-memory BFS, SSSP and CC case they report.
- Do not claim: that semi-external traversal matched parallel in-memory speed; the
  comparison is against serial BGL.

**Citation leads.** HavoqGT (Pearce, IPDPS'13, SC'14); FlashGraph; Ajwani and Meyer on
external BFS; DI-MMAP (LLNL's mmap runtime, a lead for the mapped regime).

**Decision proposed.** evidence for P2 (threads above cores); no new technique to adopt.
