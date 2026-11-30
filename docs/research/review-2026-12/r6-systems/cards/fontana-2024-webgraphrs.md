---
id: fontana-2024-webgraphrs
title: "WebGraph: The Next Generation (Is in Rust)"
authors: Tommaso Fontana, Sebastiano Vigna, Stefano Zacchiroli
year: 2024
venue: WWW 2024 Companion
doi: 10.1145/3589335.3651581
fulltext: https://hal.science/hal-04494627
local: /home/tux/graphlab/papers/r6-systems/query-sota/hal-04494627.pdf sha256:6ae43093772d9c27b43c82c9b8abed24fe919e6c9739b499268ad4d1079a8bcd
record: Crossref 10.1145/3589335.3651581 (not fetched); open copy hal-04494627
read: full
read_parts: [whole paper (4 pages), Table 2]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Results.** Random access, 10 M random nodes, best of 3, ns per arc, Java → Rust (Table 2): enwiki-2023 (degree 24.9) 61 → 31; eu-2015 (85.7) 24 → 17; swh-2023 104 → 47. i7-12700KF (first two), Xeon Gold 6342 (swh). BV read a word at a time; monomorphic decoder; Elias-Fano offsets. About 0.77 µs per list on enwiki [E].

**Takeaways.** BV is not a faster point-query format than ours: #118 measured 87-217 ns per random list on our format (other graphs; not comparable directly).

**Safe claims and do-not-claim.** Safe: "webgraph-rs reads random successor lists at 17-47 ns per arc (Table 2)". Do not compare its per-list time with ours as a ratio: different graphs and machines.

**Citation leads.** Cologni-Vigna WAW 2026 (missing).

**Decision proposed.** monitor (ADR 0004 context).
