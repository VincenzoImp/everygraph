---
id: lemire-2018-streamvbyte
title: "Stream VByte: Faster Byte-Oriented Integer Compression"
authors: Daniel Lemire, Nathan Kurz, Christoph Rupp
year: 2018
venue: Information Processing Letters
arxiv: 1709.08990
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-1709.08990.pdf sha256:b5347f7d0954fdf34c4e053374bc92b144c99c456892c1babf7f426010af0274
record: arXiv:1709.08990
read: partial
read_parts: [§ 5]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Results.** i7-4770, ClueWeb posting lists, sequential decode into 4,096-integer buffers: Stream VByte 1.1-4.0 billion integers per second, plain VByte 0.3-1.1; worst case about 70% of memcpy.

**Takeaways.** Our lists already use Stream VByte with SIMD (docs/spec/eg-adjacency.md § 2, checked). Bulk decode is near memcpy; for short lists (orkut about 76 entries) the fixed cost per call dominates. The point-query gap is in locating the list, not in decoding it (synthesis § 10).

**Safe claims and do-not-claim.** Safe: "Stream VByte decodes at 1.1-4.0 billion integers per second on long lists (§ 5)". Do not apply that rate to short random lists.

**Citation leads.** Masked VByte (arXiv 1503.07387).

**Decision proposed.** monitor.
