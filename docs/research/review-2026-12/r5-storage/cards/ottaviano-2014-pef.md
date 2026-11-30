---
id: ottaviano-2014-pef
title: Partitioned Elias-Fano Indexes
authors: Giuseppe Ottaviano, Rossano Venturini
year: 2014
venue: SIGIR 2014, pp. 273–282
doi: 10.1145/2600428.2609615
record: crossref:10.1145/2600428.2609615
fulltext: author copy (local)
local: /home/tux/graphlab/papers/storage/2014-ottaviano-pef.pdf sha256:b4a0f68c65a36e678397029f08a2b4e6ece3f3a85b25ecc038173b4b817d1c8f
code: http://github.com/ot/partitioned_elias_fano/tree/sigir14 (not cloned)
read: partial
read_parts: [abstract, §1, §2 background, §3 Elias–Fano and the motivation for partitioning, §4 two-level structure, dense chunks, cost model F, approximation algorithm (statements, not proofs), §5 setup, Tables 2–6, Fig. 1 text]
retrieved: 2026-11-30
area: r5-storage
cites: [lemire-2015-simdbp128]
cited_by: [pibiri-2020-invertedsurvey]
---
**Problem and contract.** Elias–Fano (EF) costs ≈2 + log(u/m) bits per element whatever the
local clustering. Split each sorted list into chunks, code each chunk in its own universe,
and keep Access/NextGEQ fast (§3).

**How it works.** Two levels: chunk endpoints and sizes in EF; each chunk coded in the cheapest
of EF, a bitmap (dense chunk), or nothing (chunk = full range) (§4). Fixed cost per chunk
F ≤ 2 log u + log m bits (endpoint, size, pointer). Partition: uniform (b = 128 best on Gov2,
Fig. 1) or optimal by shortest path on a sparsified DAG, linear time, within (1+ε) of optimal;
real overhead ≤ 1.5 % at ε₂ = 0.3 (§4.2, §5).

**Results, with their conditions.** 24-core Xeon E5-2697 Ivy Bridge 2.7 GHz, one thread per
query, C++11 gcc 4.9 without SIMD, memory-mapped and warm (§5). Gov2 and ClueWeb09, URL order.
- Space (Table 2), docIds bits/int: EF single 7.53/7.46, EF uniform 4.63/6.58, EF-optimal
  4.10/5.85, Interpolative 4.03/5.33, OptPFD 4.72/6.42, varint-G8IU 10.60/10.99.
- OR queries: block codecs 7–17 % faster than EF-optimal (Table 3). AND: EF-optimal 14–26 %
  faster than OptPFD, 34–40 % on selective queries (Table 4).
Counted: whole index incl. skip structures. Left out: single-list latency, short lists
separately (last block of block codecs is VByte), multithreaded throughput.

**Limits.** The authors: construction cost of the optimal partition. Ours: for a 17–76 entry
list, F (≈2 log u bits per chunk) makes partitioning useless; PEF reduces to plain EF in the
list's own range. Gains come from clustered long lists.

**Takeaways for Everygraph.**
- Index offsets (m2-03): Everygraph's byte-offset and entry-offset sequences already cost
  0.11–0.41 bits/edge; PEF could shrink them but the upside is below 0.3 bits/edge. No change.
- Compact tier (m1-16): "EF per list" is a census row; for short lists it is plain EF. PEF
  matters only for hub lists after reordering. Cheapest test: in the census hub-block count,
  add a PEF size (uniform b = 128) next to bit packing.
- Hub handling (m1-17): NextGEQ on PEF hubs would let intersections skip inside a hub list.
  The chunk-start skip of Ligra+/GBBS is the cheaper first step.
- Pure Rust: sux-rs (used by webgraph-rs) already implements EF in Rust; no PEF there (not
  checked in depth).

**Safe claims and do-not-claim.** Safe: "partitioned EF shrinks EF by 11–65 % on Gov2 and
ClueWeb09 docIds and keeps AND queries 14–26 % faster than OptPFD (Ottaviano–Venturini 2014,
Tables 2, 4)". Do not claim: gains on short lists or on graph adjacency.

**Citation leads.** Vigna quasi-succinct indices (WSDM 2013); Clustered Elias–Fano (Pibiri–
Venturini TOIS 2017, 10.1145/3052773); ds2i/pisa code.

**Decision proposed.** monitor (hub lists only; PEF size row in the census).
