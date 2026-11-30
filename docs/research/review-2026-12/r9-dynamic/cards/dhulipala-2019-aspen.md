---
id: dhulipala-2019-aspen
title: "Low-latency graph streaming using compressed purely-functional trees"
authors: Laxman Dhulipala, Guy E. Blelloch, Julian Shun
year: 2019
venue: PLDI 2019
doi: 10.1145/3314221.3314598
arxiv: 1904.08380
record: crossref:10.1145/3314221.3314598
fulltext: https://arxiv.org/abs/1904.08380 (full version)
local: /home/tux/graphlab/papers/dynamic/2019-dhulipala-aspen.pdf sha256:bc0454b9ca55954b587c8dfbf3d9374edea2c11e34f9c1e95ccd49b863774d2b
code: https://github.com/ldhulipala/aspen [no licence file, checked through the GitHub API] (not cloned in this pass)
read: partial
read_parts: [abstract, §1, §3 C-trees definition and properties, §7 setup, Tables 1, 2, 12 text, §7.5 Stinger memory, summary bullets]
retrieved: 2026-11-30
area: r9-dynamic
cites: [ediger-2012-stinger, macko-2015-llama]
cited_by: [dhulipala-2022-pactrees, su-2025-revisiting]
---
**Problem and contract.** A graph that takes batches of edge inserts and deletes from
one writer while any number of readers run whole-graph queries on consistent
snapshots. In memory. Compressed.

**How it works.** A purely functional vertex tree whose values are edge trees. Each edge
tree is a C-tree: an element becomes a chunk head when a hash of it falls in a 1/b
range; the elements after a head up to the next head form its chunk, stored as a
difference-encoded array (§3). So the chunk contents are a function of the set and the
hash function only, not of the order of the updates. A snapshot is a pointer to the
root; updates copy a path. A "flat snapshot" (an array of pointers to every vertex's edge
tree, O(n) work) removes the log-cost vertex lookup for global algorithms (§1, §5.1).

**Results, with their conditions.** 72-core 4 × Xeon E7-8867 v4, 144 threads (§7).
Memory: Twitter (2.41 B directed edges) 9.42 GB with difference encoding, 15.6 GB
without, 73.5 GB uncompressed trees (Table 2). Global algorithms 1.51× slower than Ligra+
on average (1.2–1.7×) and 1.45× on local ones (§7.7 text); 1.4× faster than GAP and 12×
faster than Galois on average. Batch updates 105–442 M updates/s for batches of 2 B on
com-Orkut (§7.4). 8.5–11.4× less memory than Stinger, 2.8–15.1× faster than LLAMA
(§1).

**Limits.** In memory; one writer; no on-disk format or durability; snapshots live only
while referenced. Its compressed size on Friendster is 19.1 GiB (PaC-trees paper,
Table 4), about 45 bits per directed entry — about twice Everygraph's 23.2.

**Takeaways for Everygraph.**
- *History independence by construction.* Hash-chosen chunk heads make the chunked
  layout of a set independent of update order. Everygraph gets the same property more
  simply: its encoder is a pure function of the lists (ADR 0028 A3, "a merged run is
  byte-identical to the run an encoder writes"). Keep A3; it is what makes `verify` able
  to check a merge byte for byte.
- *Snapshots as a root pointer* = Everygraph's commit (TOC + header flip). Readers of an
  older commit keep reading (eg-container § 11). Nothing to add.
- *Flat snapshot* = the cost of making a multi-run source look like one array. In
  Everygraph the analogue is a merged per-node view over runs (m9-11).

**Safe claims and do-not-claim.** Safe: "Aspen stores Twitter in 9.42 GB and runs global
algorithms 1.51× slower than Ligra+ on average (72 cores)." Do not claim that Aspen is
"comparable to static frameworks" without the 1.2–1.7× range.

**Citation leads.** PaC-trees/CPAM (2022); Ligra+; Stinger; LLAMA; batch-dynamic
algorithms built on Aspen (k-core, connectivity).

**Decision proposed.** reject as Everygraph's store (2× bits, in memory); adopt its
lesson on history-independent layouts (already A3).
