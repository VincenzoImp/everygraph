---
id: icebug-2026
title: Icebug, a NetworKit fork for read-only graphs on Arrow CSR
authors: Ladybug-Memory (Arun Sharma and contributors), on NetworKit
year: 2026
venue: software
code: https://github.com/Ladybug-Memory/icebug @ 3299989df9ec954285dffcfc90483fc2ce58bd0d (2026-11-19, release 13.6, MIT)
read: code
read_parts: [README.md:1-120, docs/ICEBUG_DESIGN.md (headings and §§ 1-5, 371-380), include/networkit/graph/GraphR.hpp:1-140, Graph.hpp:19-40, ReferenceGraph.hpp:1-80, GraphW.hpp:34-80, networkit/cpp/centrality/PageRank.cpp:220-360, include/networkit/community/ParallelLeidenView.hpp (comments), networkit/cpp/community/ParallelLeidenView.cpp (grep of randomness and atomics), io/ readers (grep for mmap and Parquet), CHANGES.md head; GitHub metadata (created 2026-02-01, 63 stars, releases 12.7-13.6)]
retrieved: 2026-11-30
area: r6-systems
record: none (software)
cites: [networkit-2026]
cited_by: [ladybugdb-2026, bugscope-2026]
---
**Problem and contract.** NetworKit's algorithms over an immutable graph held in Arrow
arrays. The README claims "5x more CPU and 5x more memory efficient when using columnar
memory such as Apache Arrow" (README.md:11). I found no benchmark in the repository or in
icebug-format that backs this number.

**What it replaced from NetworKit.**
- NetworKit's single `Graph` (vectors of vectors, card `networkit-2026`) became two
  concrete types: `GraphW`, the old mutable adjacency vectors (GraphW.hpp:34-66), and
  `GraphR`, a read-only CSR made of `std::shared_ptr<arrow::UInt64Array>` indices and
  indptr, out and in, plus optional `DoubleArray` weights (GraphR.hpp:18-45).
- `Graph` is now a non-owning `ReferenceGraph` that holds a `std::variant` of pointers to
  GraphW, GraphR or an `InducedSubgraphView`, resolved statically, not through a vtable
  (ReferenceGraph.hpp; Graph.hpp:33). Algorithms take `const Graph&` unchanged.
- `CoarsenedGraphView` and `ParallelLeidenView` replace the copies made at each Leiden
  coarsening level with a view (ICEBUG_DESIGN.md § 4-5).
- `fromCSR` and `fromIcebugMemGraph` build a GraphR without a copy when the column is
  one `uint64` chunk; other integer types are cast, which allocates (README).

**Its CSR and Arrow/Parquet use.** 8 B per entry (u64), 8 B per node for indptr, and for
a directed graph both out and in arrays: 16 B per edge. Weights add 8 B per entry. GraphR
has no Parquet reader; Parquet ("icebug-disk") is read by LadybugDB or by pyarrow, and
the arrays must then be in memory. The only memory maps in the C++ tree are NetworKit's
text and binary readers (io/MemoryMappedFile.cpp).

**Out of core or not.** Not out of core. An Arrow array from a memory-mapped Arrow IPC
file would work through the page cache, but nothing in the code plans for it.

**Determinism.**
- PageRank (shared with NetworKit): pull with one division per edge (`scoreData[v] * w /
  deg[v]`), an OpenMP reduction for the sink mass, and an L1 or L2 norm pass every
  iteration (PageRank.cpp:259-345). The pull sum per node is sequential. The sink
  reduction's order depends on the thread count, so directed results can differ in the
  low bits across thread counts.
- `ParallelLeidenView`: shuffles with per-thread generators, atomics on volumes and
  moves (ParallelLeidenView.cpp:329-680). Its own header warns that it "might create a
  small fraction of disconnected communities" and can have lower modularity than other
  Leiden implementations and even Louvain (ParallelLeidenView.hpp, constructor doc).
- Seeding is NetworKit's: `seed + omp_get_thread_num()` (networkit Random.cpp:31), so
  random streams depend on the thread count.

**Kernels.** All of NetworKit's: centrality, community, components, distance, embeddings,
generators and so on (card `networkit-2026`). The new work is in the graph layer, views
and Leiden. Releases add SIGMOD'25 exact parallel core decomposition (13.5) and Steiner
k-core (13.6) (LadybugDB gds_registry.cpp:5-15).

**Memory use (owner's emphasis 1).** None managed. Everything is in RAM, sized by the
graph; no budget, no refusal, no estimate.

**Code structure (owner's emphasis 2).** NetworKit's module tree (`centrality/`,
`community/`, …; each algorithm a class with `run()`), plus a graph abstraction that
splits storage (GraphR, GraphW) from algorithms through a static variant handle. This is
the same separation our `Source` trait aims at, done with C++ templates and concepts
(`GraphLike`, GraphR.hpp:95-140).

**Results, with their conditions.** None published. The only notebook in our earlier
download is an 18-node example (sota-2026-11-26/papers/ingest-query/icebug/mem.ipynb).

**Is our lead over NetworKit still true against Icebug?** Our official orkut runs
(`bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`, idle, 16 cores, f64,
warm, kernel time, median of 5) give:

| Kernel, 16 threads | Everygraph | NetworKit 11.3 | Ratio |
|---|---|---|---|
| PageRank, 20 iterations | 0.504 s, 1.03 GiB peak | 2.738 s, 6.28 GiB peak | 5.4× |
| WCC | 0.020 s | 0.25 s | 12× |
| k-core | 0.575 s | 0.585 s | 1.0× |
| Leiden | 5.25 s (lab, deterministic) | 5.58 s (ParallelLeiden), 9.14 GiB | 1.06× |

What Icebug changes, by reading the code (not measured):
- *Memory:* GraphR removes the vectors of vectors. For orkut (3.07 M nodes, 234.4 M
  adjacency entries) the CSR is about 1.9 GB (arithmetic: 234.4 M × 8 B + 3.07 M × 8 B),
  against about 0.94 GB for our raw u32 CSR (234.4 M × 4 B + offsets). So the memory lead
  narrows from about 6× at peak to about 2× on the graph, if Icebug's working arrays stay
  as they are. Our compressed default is smaller again.
- *PageRank speed:* the PageRank code is unchanged: a division per edge and a norm pass
  per iteration remain. CSR traversal removes one pointer chase per node. My estimate:
  some of the 5.4× gap closes, most stays. This is an estimate, not a measurement.
- *k-core and Leiden:* we are level today. A memory-lean ParallelLeidenView may reach our
  memory but keeps its non-determinism and the disconnected-community warning.
- *Determinism:* our lead holds by construction: Icebug promises none.

So the lead is probably smaller but still there on PageRank and WCC, and on determinism.
It is untested; the experiment below decides it.

**Takeaways for Everygraph.**
1. *Experiment E-r6-1:* Icebug 13.6 from PyPI on orkut and Friendster through
   `Graph.fromCSR` on our raw u64 export, against our kernels: PageRank 20 iterations
   f64, WCC, k-core, ParallelLeidenView, at 1 and 16 threads, interleaved, under
   `MemoryMax`. Cost in the experiment section of the synthesis.
2. *Static dispatch over storage kinds* (ReferenceGraph): a design reference for r2's
   "one contract, several physical strategies".
3. *A uint64 Arrow CSR is the de facto interchange* between Icebug and LadybugDB. See
   card `ladybugdb-2026`, takeaway 1.

**Safe claims and do-not-claim.** Safe: "Icebug's GraphR holds the graph as uint64 Arrow arrays (GraphR.hpp)"; "Icebug's ParallelLeidenView warns that it may create disconnected communities (its header)". Do not claim: Icebug's "5x CPU and memory" (no benchmark found); a measured lead over Icebug (not run).

**Citation leads.** SIGMOD'25 parallel core decomposition (in Icebug 13.5); GVE-Leiden (Sahu) cited in the ParallelLeidenView header; icebug-format.

**Decision proposed.** experiment (E-r6-1). Icebug is the nearest library competitor for
in-RAM analytics in Python. It is not a component for us: it has no budget and no
determinism, and it pulls in Arrow 26 and OpenMP.
