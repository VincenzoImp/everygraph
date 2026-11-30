---
id: mohan-2021-coordl
title: Analyzing and Mitigating Data Stalls in DNN Training
authors: Jayashree Mohan, Amar Phanishayee, Ashish Raniwala, Vijay Chidambaram
year: 2021
venue: PVLDB 14(5):771–784
doi: 10.14778/3446095.3446100
record: Crossref 10.14778/3446095.3446100
fulltext: https://www.vldb.org/pvldb/vol14/p771-mohan.pdf
local: /home/tux/graphlab/papers/r11-architecture/2021-mohan-coordl.pdf sha256:b19e3e98409b832acabd60e1000f24964ef53472fdb7988d086adfef052dc026
read: partial
read_parts: [§4.3.2, §4.4 and Fig. 10, §5.1 Eq. 1, §6.1 MinIO and Fig. 12, §7.1–7.2 cache-miss numbers]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: [khan-2023-shade, dryden-2021-nopfs]
---
Read by a helper agent of this area; the coordinator of the area verified the two MinIO
sentences in the text copy (lines 912 and 919).

**Problem and contract.** Training reads every item once per epoch, for many epochs, from
a dataset larger than memory. Goal: the fewest storage reads per epoch.

**How it works.** MinIO: "items, once cached, are never replaced"; misses after the first
epoch are read from storage and not inserted, so "every epoch beyond the first gets
exactly as many hits as the number of items in the cache", and reads per epoch fall to
the dataset minus the cache. User-space cache, not a kernel policy. Eq. 1 of DS-Analyzer
predicts the fetch time per epoch from the cached fraction x:
T = D·x/C + D·(1 − x)/S (C the cache rate, S the storage rate).

**Results, with their conditions.** §4.3.2: with 35% of a 146 GiB dataset cacheable, the
ideal is 65% read per epoch; the Linux page cache read 85%. §7.2 (ShuffleNet on
OpenImages, 65% cacheable): MinIO 35% misses, DALI with shuffling 53%, DALI sequential
66%. The paper calls sequential access "a pathological case for the Linux LRU page
cache". Up to 1.8× faster training on one server.

**Limits.** Random order within an epoch; kernels of 2020, before MGLRU was common;
speedups mix I/O and preprocessing.

**Takeaways for Everygraph.**
- The direct precedent for a resident-prefix source: a fixed fraction held in an owned
  buffer charged to the ledger, the rest streamed (with direct I/O, so that it does not
  compete in the page cache). The bytes read per pass become exactly (1 − f)·D:
  deterministic and explainable.
- Eq. 1 is the shape of the cost per pass; for us the rates are CPU-bound costs per byte,
  measured, not drive rates (synthesis, design note 1).
- Over an ideal page cache with alternating scans, the saving in bytes is about zero; the
  gain must come from avoiding page-cache CPU work and copies. That is what E2 measures.

**Safe claims and do-not-claim.** Safe: "for pass-based access, a never-evict cache gives
exactly its size in hits per later pass; in their setup the Linux page cache missed about
20 points more than ideal." Do not claim this transfers unchanged to sequential order on
MGLRU kernels.

**Citation leads.** The DS-Analyzer technical report (their ref. 55); Quiver; NoPFS.

**Decision proposed.** adopt the resident-prefix design and the per-pass cost shape,
after experiment E2.
