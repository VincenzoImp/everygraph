---
id: fontana-2024-webgraphrs
title: "WebGraph: The Next Generation (Is in Rust)"
authors: Tommaso Fontana, Sebastiano Vigna, Stefano Zacchiroli
year: 2024
venue: Companion Proceedings of the ACM Web Conference 2024 (WWW '24 Companion), pp. 686–689
doi: 10.1145/3589335.3651581
record: crossref:10.1145/3589335.3651581
fulltext: local copy (open author version)
local: /home/tux/graphlab/papers/storage/2024-fontana-webgraphrs.pdf sha256:4750350a9acecbed868d5be8e1e1b4389d0dbcfa7d897aed5ee8c048b693986f
code: https://github.com/vigna/webgraph-rs (code read in webgraph-rs-2026 @ e143cbc8, Apache-2.0 OR MIT)
read: full
read_parts: [§1–7, Tables 1–2]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph]
cited_by: []
---
**Problem and contract.** A clean-slate Rust port of the WebGraph framework (BV format), with
crates dsi-bitstream (bit streams read by words), sux (composable Elias–Fano with rank/select),
epserde (ε-copy memory-mapped deserialization) and mem_dbg. Same BV format and semantics as
the Java version.

**How it works.** Word-at-a-time bit reading with native endianness and optional decode
tables for small codes (§4). A monomorphic decoder with static dispatch, and one with function
pointers for any parameters. Graph pointers in Elias–Fano. Labels are "labelings" zipped onto
graphs; BV components may use any encoder (§4).

**Results, with their conditions.** Rust 1.75 vs GraalVM 21 Java; enwiki-2023 and eu-2015 on an
i7-12700KF, swh-2023 on a Xeon Gold 6342; best of 3; random access = successors of 10 M random
nodes; BFS = whole-graph visit (§5).
- Sizes (Table 1): enwiki-2023 13.55 bits/arc (deg 24.9), eu-2015 1.19 (deg 85.7), swh-2023 3.07.
- Random access ns/arc (Table 2): enwiki 61 → 31, eu-2015 24 → 17, swh 104 → 47 (Java → Rust).
  Our product: enwiki ≈ 31 ns × 24.9 ≈ 0.77 µs per list.
- BFS ns/node: enwiki 1,450 → 734; eu-2015 1,580 → 971; swh 1,140 → 359.
- Future work: ANS gives a further 10–15 % (eu-2015 hc 0.9 → 0.8 bits/arc) at about half the
  decode speed (§6).
Counted: one thread, warm. Left out: multithreaded scans, comparison with byte codecs, wasm.

**Limits.** The authors: Rust version not yet at feature parity. Ours: only three graphs, two
machines; no list-length breakdown; 31 ns/arc is ≈30 M arcs/s per thread on a social-like graph,
far below a byte codec; nothing on wasm32 (the issue m2-15 records native dependencies).

**Takeaways for Everygraph.**
- m2-15 (webgraph feature): this is the dependency's design paper. The ≈100 M arcs/s figure in
  m2-15 matches eu-2015 (17 ns/arc) but not enwiki (31 ns/arc); quote per graph.
- Compact tier (m2-20): BV through webgraph-rs gives ≈0.77 µs per enwiki list (estimate from
  Table 2); random access at that cost is acceptable for an archival tier.
- Codec 0: no change.
- Cheapest test: none new; m2-15 acceptance covers import time.

**Safe claims and do-not-claim.** Safe: "the Rust WebGraph reads successors at 17–47 ns/arc
in random access, 1.4–2.2× faster than Java (Fontana et al. 2024, Table 2)". Do not claim: a
general arcs/s figure for BV, any wasm support, or the ANS numbers as measured results (they
are preliminary, §6).

**Citation leads.** Cologni–Vigna WAW 2026 (missing, see webgraph-rs-2026); Koohi Esfahani et
al. trillion-scale datasets (BigData 2023); ε-serde docs.

**Decision proposed.** monitor (input to m2-15; no new experiment).
