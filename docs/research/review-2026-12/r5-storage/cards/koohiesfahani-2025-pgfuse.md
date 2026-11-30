---
id: koohiesfahani-2025-pgfuse
title: Accelerating Loading WebGraphs in ParaGrapher (PG-Fuse and CompBin)
authors: Mohsen Koohi Esfahani
year: 2025
venue: arXiv preprint
arxiv: 2507.00716
record: openalex:W4416887889; arxiv:2507.00716 (no published version found)
fulltext: https://arxiv.org/abs/2507.00716
local: /home/tux/graphlab/papers/ingest-query/2025-koohiesfahani-paragrapher-accel.pdf sha256:04f7f4d3ccb49154329f4b13d98d73825ab4b46f26f6f287330d7e8ed2822592
code: https://github.com/MohsenKoohi/WG2CompBin, https://github.com/MohsenKoohi/ParaGrapher (not cloned)
read: full
read_parts: [§I–VI, Table I, Figs. 1–4 (captions and text; bar values not extractable)]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph, chen-2023-compressgraph, koohiesfahani-2024-paragrapher]
cited_by: [koohiesfahani-2024-paragrapher]
---
**Problem and contract.** Two fixes for ParaGrapher's slow decode on fast storage:
PG-Fuse, a FUSE caching file system with 32 MiB blocks, and CompBin, a CSR whose ids use
⌈log2|V| / 8⌉ bytes (so 4 bytes, i.e. plain binary CSR, for every graph with |V| ≥ 2^24).

**How it works.** PG-Fuse turns the JVM's 128 kB reads into 32 MiB block reads and caches
blocks with an atomic per-block state (-3..>0, Fig. 1) and LRU revocation (§III). CompBin
decodes an id with b shifts and adds (Eq. 1).

**Results, with their conditions.** 2 × EPYC 7702, 128 c, 2 TB, shared Lustre with an SSD
pool (§V-A). PG-Fuse: 0.9–7.6× faster load; 10% slower on twitter-2010 (§V-B). CompBin:
21.8× on enwiki-2023 (3-byte ids), and for graphs "smaller than g500" binary CSR beats
WebGraph with or without PG-Fuse (§V-C). The crossover: when WebGraph is smaller than
binary CSR by less than ~50 GiB, binary wins; above ~100 GiB, WebGraph wins (Fig. 4, §V-D).
The thresholds depend on storage bandwidth and core count. No absolute times in the text.

**Limits.** Shared Lustre (noisy); figures only; one machine; the threshold is a statement
about this Java decoder at 128 cores. Twitter-2010 WebGraph 2.5 GiB vs CompBin 5.8 GiB
(Table I) still loads faster as binary.

**Takeaways for Everygraph.**
1. Independent evidence that a slow heavy codec loses to raw arrays on fast storage unless
   the size gap is large. It supports ADR 0004's light codec (Stream VByte) over BV-style
   codecs for the default store; it does not tell us whether `.eg` beats raw (see
   koohiesfahani-2024-paragrapher, takeaway 1, for the test).
2. Large read requests matter on network file systems: our readers should issue ≥ MiB
   reads. Cheap check in `everygraph-io`; no ADR.

**Safe claims and do-not-claim.** Citable, with conditions (2 × EPYC 7702,
128 cores, shared Lustre): PG-Fuse loads 0.9–7.6× faster than plain ParaGrapher, and binary
CSR beats WebGraph unless WebGraph saves more than about 50–100 GiB (Fig. 4, §V-D). Do not
claim: absolute load times (none in the text) or that the crossover holds for other
decoders, storage or core counts.

**Citation leads.** WG2CompBin and ParaGrapher code (not cloned).
No published version found.

**Decision proposed.** monitor — no new technique for us; it is supporting evidence.
