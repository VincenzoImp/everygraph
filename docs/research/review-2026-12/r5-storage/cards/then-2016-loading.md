---
id: then-2016-loading
title: "Evaluation of parallel graph loading techniques"
authors: Manuel Then, Moritz Kaufmann, Alfons Kemper, Thomas Neumann
year: 2016
venue: GRADES 2016 (SIGMOD workshop), pp. 1–6
doi: 10.1145/2960414.2960418
record: crossref:10.1145/2960414.2960418
fulltext: owner download (ACM), 2026-11-30
local: /home/tux/graphlab/papers/r5-storage/2016-then-loading.pdf sha256:a170eaedd17a65163eedce3f1222fc00c9d52814e8fa3bd4c4ebdca4985f6c82
code: none
read: full
read_parts: [all 6 pages: §1–7, Figs. 1–4, Tables 1–2]
retrieved: 2026-12-01
area: r5-storage
cites: [muehlbauer-2013-instantloading]
cited_by: [koohiesfahani-2025-pgfuse]
---
**Problem and contract.** Load a text or binary edge list into an in-memory CSR (or a map of
neighbour lists) with dense ids, on all cores. Output: CSR with or without sorted lists; ids
relabelled to 0…n−1 in first-seen order; not deduplicated; not persisted.

**How it works.** Two processes (§2, Fig. 1). Single pass: parse into thread-local
neighbour lists partitioned by source, count degrees, write the CSR from vertex ranges.
Two pass: count and build the id map on the first read, write the CSR directly on the
second; about 50% less memory, slower (§6.4). Parsing: `iostream`, `strtol` (2–3× faster), a
hand loop `id = id*10 + c − '0'` (8–11× faster again); SIMD parsing gave no further gain;
binary input 8× faster than the hand loop (§6.2, Fig. 2). Relabelling (§4): global map with
an atomic counter, cached global map, global or local collection; global map is less than 2×
slower than no relabelling and best overall (Fig. 3).

**Results, with their conditions.** 2× Xeon E5-2660 v2 (40 threads), 256 GB, input on a
ramdisk. LDBC SNB SF1000 (3.6 M nodes, 447 M edges, 12 GB) and Twitter (41.6 M, 1.5 B, 25 GB
text). Twitter, non-partitioned input, global map, CSR (Table 1): load 34 s unsorted, 37 s
with sorted lists, 25 s into a map without relabelling, which then runs PageRank 5.9× slower
(193 s against 33 s for 20 iterations). Table 2 gives 88 s (non-partitioned) and 34 s
(source-partitioned) for Twitter, against PGX 2,153 s and GraphBIG out of memory; LDBC 24 s
and 7 s. **Tables 1 and 2 disagree** for the same case (34–37 s against 88 s); the paper does
not say why.

**Limits.** RAM-disk input, no I/O; no deduplication, no self-loop removal, no persistence;
a 2016 machine; per-edge times only as bar charts.

**Takeaways for Everygraph.** One more published loader below our output contract (sorted,
deduplicated, id-mapped, persisted, deterministic): it supports T20's point that no loader
measures our contract. Two facts worth keeping: sorting the neighbour lists cost 3 s of 37 s
on Twitter (about 8%), and a two-pass load halves peak memory at the cost of a second parse,
which is our trade under a budget (m2-08, m2-25). Its first-seen dense ids are m2-07's
default.

**Safe claims and do-not-claim.** Safe: on 40 threads with input on a ramdisk, Twitter (1.5 B
edges) loaded into a relabelled CSR in 34 s, 37 s with sorted lists (Table 1); the two-pass
process used about 50% less memory (§6.4). Do not claim: a single Twitter load time without
noting the 34–88 s disagreement between Tables 1 and 2.

**Citation leads.** Mühlbauer et al., instant loading (carded); PGX loader; LDBC SNB.

**Decision proposed.** monitor; supports T20 and the two-pass design of m2-08.
