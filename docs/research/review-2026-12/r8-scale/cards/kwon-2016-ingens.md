---
id: kwon-2016-ingens
title: "Coordinated and efficient huge page management with Ingens"
authors: Youngjin Kwon, Hangchen Yu, Simon Peter, Christopher J. Rossbach, Emmett Witchel
year: 2016
venue: OSDI 2016, pp. 705–721
doi: none
record: publisher page https://www.usenix.org/system/files/conference/osdi16/osdi16-kwon.pdf (title page read; the DBLP API did not answer on 2026-11-30)
fulltext: https://www.usenix.org/system/files/conference/osdi16/osdi16-kwon.pdf
local: /home/tux/graphlab/papers/r8-scale/2016-kwon-ingens.pdf sha256:e93f57e502892545416911de5d996922d1edb2dd29bf459a4662ee324c829c44
read: abstract
read_parts: [abstract, §1]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** Linux THP's best-effort promotion causes latency, bloat and
unfairness.

**Results (abstract).** Ingens manages contiguity as a resource: up to 18% performance,
41% lower tail latency, memory bloat from 69% to under 1%.

**Takeaways for Everygraph.** OS-level; it explains why THP alone is unreliable under
pressure (manocha-2022-pagesize) and why an engine with a hard budget must count the
rounding of huge-page-backed arrays (up to 2 MiB per segment) in its ledger.

**Decision proposed.** monitor.
