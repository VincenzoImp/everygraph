---
title: Id mapping: a staged loop for billions of endpoints
milestone: M2 · Format and ingest
labels: type:feature, area:ingest, P2, risk:low, size:S
---
**Closed by the review of 2026-12.** Dropped: its target is met, and the structure it would speed up may go. 3.6 B endpoint mappings ran in 34–37 s, official (`bench/results/id-dictionary/20261125T220117Z-c855fdd77cf9.jsonl`; #34), below the < 60 s this issue aimed at. Whether the minimal perfect hash stays at all is decided by {{#f0-07-ingest-ids}}, which compares it with a sort-based mapping. If the hash stays and the mapping loop is a measured bottleneck of {{#f2-06-ingest-product}}, PtrHash's staged loop (SEA 2025, appendix A) is the lead to try there.
