---
id: macko-2015-llama
title: "LLAMA: Efficient graph analytics using Large Multiversioned Arrays"
authors: Peter Macko, Virendra J. Marathe, Daniel W. Margo, Margo I. Seltzer
year: 2015
venue: ICDE 2015, pp. 363–374
doi: 10.1109/ICDE.2015.7113298
record: crossref:10.1109/icde.2015.7113298; s2:c96bc5bc307d802f8dc6d1abb2ded9f2fc60109c
fulltext: owner download 2026-11-30 (Harvard DASH open-access copy, http://nrs.harvard.edu/urn-3:HUL.InstRepos:22713050)
local: /home/tux/graphlab/papers/r9-dynamic/2015-macko-llama.pdf sha256:5495d17ca4e715d05967f71408b72346341db75e088807494614db076ed22898; code at /home/tux/graphlab/scratch/competitors/llama
code: https://github.com/goatdb/llama @ cbc97393442d810d68cf9f92f238d9424586b45d (BSD-style, Harvard College and Oracle Labs, 2014)
read: full
read_parts: [paper §I–§VII, Tables I–III, Figs. 1–8; code read earlier: README.txt, ll_mlcsr_helpers.h, ll_mlcsr_sp.h, ll_mlcsr_graph.h]
retrieved: 2026-11-30
area: r9-dynamic
cites: [khurana-2013-deltagraph, han-2014-chronos]
cited_by: [yu-2024-lsmgraph, su-2025-revisiting, dhulipala-2019-aspen]
---
**Problem and contract.** A mutable graph store based on CSR that stays close to static
CSR speed in memory, works out of memory, and keeps each batch of updates as a
read-only snapshot for whole-graph analysis on a consistent view (§I).

**How it works (paper and code agree).**
- *Snapshots as levels* (§II): the first load is snapshot 0; each later batch is a delta
  snapshot holding only the new edges. A node's list is a chain of fragments; each delta
  fragment ends with a 16-byte continuation record to the older fragment.
- *Vertex table* (§II-A): one multiversioned array (LAMA), copy-on-write by pages through
  an indirection array; a snapshot copies only the indirection array. Each vertex entry
  holds (snapshot, offset, fragment length, degree). 16 snapshots per file on disk; data
  loaded by `mmap`.
- *Deletions* (§II-B): by default the whole list is rewritten into the new snapshot
  without the edge; optionally a deletion vector ("deleted in snapshot k"), stored in the
  top 16 bits of a 64-bit target id.
- *Writes* go to an in-memory delta map; a snapshot is cut from it. Merging (§II-E):
  "for each vertex, read its adjacency list, sort it … and write it out"; only the
  most recent snapshots can be merged.
- Design choices measured (§III): writing only new edges per snapshot beat writing whole
  lists once the graph falls out of memory; an own buffer pool with pin counts or hazard
  pointers cost 50% (PageRank) to 200% (triangle counting) over `mmap` *in memory*
  (§III-D); the LAMA indirection cost 5.0% on triangle counting and nothing measurable
  on PageRank (§III-C).

**Results, with their conditions.** Commodity: Core i3, 4 threads, 8 GB RAM, Samsung 840
Pro SSD; BigMem: 64-core Opteron, 256 GB. Twitter-2010 (1.47 B edges, 11.9 GB in LLAMA)
is out of memory on Commodity.
- One snapshot, Twitter on Commodity (Table I-b): PageRank 10 iterations 607.6 s vs
  GraphChi 1,260.9 and X-Stream 1,942.9; BFS 233.8 vs 1,334.9 and 1,124.7. In memory on
  BigMem, LLAMA is 3% (PageRank) to 18% (BFS) slower than Green-Marl's immutable CSR on
  Twitter (§V-B).
- *Many snapshots* (§V-C, Figs. 3–4; Twitter, Commodity, 80% base + 20% spread uniformly
  over the other snapshots, the authors' worst case): PageRank slows 1.2% per snapshot
  from 1 to 11 snapshots, then 0.08% per snapshot to 101 and 0.04% to 201; BFS 1.8%, then
  0.25% and 0.09%. Size grows from about 12 GB (1 snapshot) to 22 GB (11) and 187 GB
  (201), mostly the per-snapshot vertex tables; keeping only the newest vertex table
  gives about 14.5 GB at 201 (21% over one snapshot). Merging all snapshots takes almost
  the same time at any count (I/O bound).
- Steady state proposed: a snapshot every 10 s and merges of 12 at a time keep at most
  24 snapshots (§V-C).

**Limits.** Ids are 64-bit by default; deletions with persistence are "currently broken"
in the released code's README; LSMGraph reports LLAMA "cannot handle deletion operations
correctly" (`yu-2024-lsmgraph` §5.2). Only recent snapshots can be merged. Third parties
measured Aspen 2.8–15.1× faster (`dhulipala-2019-aspen` §1) and LLAMA at 4.2× LSMGraph's
space (`yu-2024-lsmgraph` §5.4).

**Takeaways for Everygraph.**
- *Reads over several runs cost little, out of core, on an SSD*: about 1–2% per run for
  the first ten runs and much less after (PageRank, BFS; one graph). This is the closest
  published answer to E1 (§ 10 of the synthesis) and supports leveled merging with a
  small number of runs. It is one system and one graph; E1 is still needed for
  Everygraph's compressed runs and canonical merged order.
- *Space, not speed, is what many versions cost*: a full vertex index per version grew the
  store 15× at 201 versions. Everygraph keeps a sparse index per run and readable older
  commits; it must not keep a dense per-version node index.
- *Edge ids must not depend on run position* (R3): LLAMA's code encodes edges as
  `(level, index)`, which changes meaning on merge.
- A deletion as "visible until snapshot k" in the edge record is one more form of
  retraction to compare in m9-04 (R6).

**Safe claims and do-not-claim.** Safe: "In LLAMA, PageRank slowed about 1.2% per
snapshot over the first 11 snapshots and about 0.08% per snapshot after, out of core on an
SSD (Macko et al. 2015, §V-C)." Do not generalize to compressed runs or to other graphs.

**Citation leads.** Macko's PhD thesis (Harvard 2015); Lin, Chau, Kang (mmap for graph
computation, BigData 2013); GraphOne; LSMGraph.

**Decision proposed.** reject as a design; adopt its multi-snapshot measurement as prior
evidence for E1.
