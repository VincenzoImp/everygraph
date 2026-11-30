---
id: perez-2015-ringo
title: "Ringo: Interactive Graph Analytics on Big-Memory Machines"
authors: Yonathan Perez, Rok Sosič, Arijit Banerjee, Rohan Puttagunta, Martin Raison, Pararth Shah, Jure Leskovec
year: 2015
venue: Proceedings of the 2015 ACM SIGMOD International Conference on Management of Data (demo), pp. 1105–1110
doi: 10.1145/2723372.2735369
record: crossref:10.1145/2723372.2735369
fulltext: http://cs.stanford.edu/people/jure/pubs/ringo-sigmod15.pdf (author copy)
local: /home/tux/graphlab/papers/ingest-query/2015-perez-ringo.pdf sha256:4a3e5d98b11fffbada8a6f119d234d762b19ac72f0b2ded7bc7fb58337b4a8b6
code: https://github.com/snap-stanford/snap @ 6924a035aabd1ce0a547b94e995e142f29eb5040 (BSD-3-Clause; commit of 2023-02-27, not the 2015 code)
read: full
read_parts: [§1–5, Tables 1–6, snap-core/conv.h:192–523 (ToGraphMP), snap-core/table.cpp:5297–5410 (key-value quicksort), glib-core/ds.h:987–1000 (CopyUniqueFrom)]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
---
**Problem and contract.** An in-memory Python + C++ (SNAP, OpenMP) system that builds
graphs from relational tables and runs SNAP's algorithms (§1–2). A directed graph is a
hash table of nodes; each node has a sorted in-vector and out-vector (§2.2, §2.4). Node ids
are the table values (int, or string-pool ids); there is no renumbering into 0..n−1. All
data in RAM; no persistence of the graph in the measured path; no memory budget.

**How it works.** Table → graph is "sort-first" (§2.4; `ToGraphMP`, conv.h:192):
copy source and destination columns twice (4 arrays, l. 203–243), sort (src, dst) and
(dst, src) pairs with a parallel quicksort on the full pair (table.cpp:5297–5410, OpenMP
tasks above 500 K elements), cut the sorted arrays at node boundaries per thread, count
nodes per part, merge the two node lists, then copy each node's run into its vectors with
`CopyUniqueFrom` (conv.h:509, 516; ds.h:987), which drops adjacent repeats. So lists are
**sorted and deduplicated**, and the order is a total order on (node, neighbour), hence
**independent of thread count** (in this code; the pivot is random but the result is
fixed). The reserve loop runs on 1 thread (conv.h:461).

**Results, with their conditions.** Machine (§3): 4× Xeon E7-4870 (40 cores, 80
hyperthreads), 2.4 GHz, 1 TB RAM, CentOS 6.4; mean of 5 runs.
- Table → graph (Table 5): LiveJournal 69 M edges, 8.5 s, 13.0 M edges/s; Twitter2010
  1.5 B edges, 81.0 s, 18.0 M edges/s. Graph → table: 1.5 s and 29.2 s (46.0 and
  50.4 M edges/s).
- **What is counted:** only the conversion from an in-memory table. Loading the text file
  into the table (`LoadTableTSV`) is not in Table 5 and has no figure. Output: in- *and*
  out-adjacency (2 entries per edge), sorted, deduplicated, in RAM, not written.
- Memory (Table 2): Twitter2010 text 26.2 GB, table 23.5 GB, graph 13.2 GB (≈ 4.5 B per
  stored entry with in+out). Peak during conversion not reported; by the code it holds the
  table, four 4-byte column copies (16 B/row, ~24 GB for Twitter) and the graph at once.
- Other tables (3, 4, 6): PageRank 10 iterations 60.5 s and triangles 263.6 s on Twitter;
  select and join rates. Not ingest.

**Limits.** A 2-page demo: no breakdown by phase, no scaling curve, no thread count other
than "80 hyperthreads". The code read is SNAP 2023, not the 2015 Ringo branch. `TInt` is a
32-bit `int`, so row counts and ids are limited to 2^31; `CompareKeyVal` returns `K1 − K2`
(table.cpp:5306), which overflows for ids more than 2^31 apart. Hash-table graph, not CSR.

**Takeaways for Everygraph.**
- Ringo is the one loader read in this set whose output matches Everygraph's contract on
  order (sorted, deduplicated, deterministic, both directions). Its rate is the useful
  floor for that contract on 2015 hardware: 13–18 M edges/s on 40 cores *excluding text
  parsing*. Everygraph's ADR 0026 rates (lj 90 M rows/s; Friendster 62 M rows/s sustained,
  32 threads, text included, persisted) are 3.4–7× higher; the comparison crosses a decade
  of hardware and is not like with like. Use it only to say that a sort-first, deterministic
  build was already the practical choice in 2015, not as a competitor number.
- m2-08 sorts per bucket after a scatter; Ringo sorts the whole edge array twice on pair
  keys. Ringo's way costs O(m log m) with 16 B/row of copies; m2-08's bucketed counting
  scatter is the cheaper path to the same canonical output. Nothing to adopt.
- Pure Rust: none (SNAP is C++; snap.py is a SWIG binding). BSD-3-Clause.

**Safe claims and do-not-claim.** Safe: "Ringo converts an in-memory table of 1.5 B
edges into a hash-table graph with sorted, deduplicated in- and out-lists in 81 s on
80 hyperthreads (SIGMOD 2015 demo, Table 5)." Do not claim: a text-to-graph rate (parsing
is not counted); that Ringo produces a CSR; determinism of the 2015 binary (only the 2023
code was read).

**Citation leads.** Ringo's own references are distributed systems and GraphChi/TurboGraph,
not loaders. SNAP's later `LoadTableTSV` parallel loader (`TTable::LoadSSPar`,
table.cpp:507) could be read if a text-rate number for SNAP is needed (low priority).
Citers not fetched (Semantic Scholar 429).

**Decision proposed.** reject as a design source; keep as context for "sorted and
deduplicated" contracts. Correct sota-ingest-query.md, which lists Ringo's 13.0 and
18.0 M edges/s without saying the text parse is excluded and the output has two directions.
