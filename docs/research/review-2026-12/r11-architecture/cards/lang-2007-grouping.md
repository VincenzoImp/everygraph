---
id: lang-2007-grouping
title: Increasing Buffer-Locality for Multiple Relational Table Scans through Grouping and Throttling
authors: Christian A. Lang, Bishwaranjan Bhattacharjee, Tim Malkemus, Sriram Padmanabhan, Kwai Wong
year: 2007
venue: ICDE 2007, pp. 1136–1145
doi: 10.1109/ICDE.2007.368972
record: Crossref 10.1109/icde.2007.368972
fulltext: not obtained (missing.md); a companion VLDB 2007 industrial paper was read
local: /home/tux/graphlab/papers/r11-architecture/2007-lang-indexscans.pdf (companion only) sha256:b64b3c9e043810afb25e10fe593657960883a13d7dc7a966139f9fede0657b93
read: secondary
read_parts: [companion paper §1, its description of this work]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: [switakowski-2012-pbm]
---
DB2 groups concurrent scans so that trailing scans reuse the leader's pages, and throttles
fast scans so that groups hold. Everygraph runs one scan per pass, so this matters only if
two kernels ever share one adjacency stream (scan sharing, QUESTIONS.md "The engine").
**Decision proposed.** defer.
