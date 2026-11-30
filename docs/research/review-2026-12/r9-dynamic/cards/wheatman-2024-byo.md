---
id: wheatman-2024-byo
title: "BYO: A Unified Framework for Benchmarking Large-Scale Graph Containers"
authors: Brian Wheatman, Xiaojun Dong, Zheqi Shen, Laxman Dhulipala, Jakub Łącki, Prashant Pandey, Helen Xu
year: 2024
venue: PVLDB 17(9) 2024, pp. 2307–2320
doi: 10.14778/3665844.3665859
record: crossref:10.14778/3665844.3665859
fulltext: https://www.vldb.org/pvldb/vol17/p2307-wheatman.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2024-wheatman-byo.pdf sha256:3aa84f738d7734f140a918c15230e88112eba33af543f1c4bf982114066f7015
code: BYO on top of GBBS (not cloned)
read: partial
read_parts: [abstract, §1, §2 API levels, setup (§6), §6 results text incl. Table 5 summary and space usage]
retrieved: 2026-11-30
area: r9-dynamic
cites: [dhulipala-2019-aspen, dhulipala-2022-pactrees, pandey-2021-terrace, wheatman-2023-cpma]
cited_by: []
---
**Problem and contract.** An apples-to-apples comparison of graph *containers*, not
systems: the same 10 GBBS algorithms over 20+ containers and 10 graphs, through one
small API.

**How it works.** BYO implements the Ligra/GBBS interface on top of a minimal container
API (a few neighbourhood operations), so any container plugs in; optimizations such as
"inline" small neighbour sets are made available to all (§1–§2).

**Results, with their conditions.** Dual Xeon Gold 6338, 64 cores, 128 hyper-threads,
1 TiB (setup). Over 100 settings (10 algorithms × 10 graphs), the specialized dynamic
containers (PaC-trees, Terrace, DHB, CPMA, SSTGraph, Aspen) are 1.11–1.44× slower than
CSR on average; an off-the-shelf B-tree with the inline optimization is 1.22× slower;
the best is a vector of uncompressed PaC-trees + inline at 1.11× (§6, Table 5 text).
A reduced API costs 1.16× (abstract). Compression halves space; bytes per edge vary 2–10×
across graphs for one container (§6).

**Limits.** In memory; no out-of-core case; compares against uncompressed CSR.

**Takeaways for Everygraph.**
- *Anti-echo correction.* With many threads and a common algorithm layer, the read cost
  of good dynamic containers is 1.1–1.4× of CSR, not the 2.4–11× of the single-threaded
  `su-2025-revisiting`. The case for immutable compressed runs in Everygraph must
  therefore rest on space (compression, out of core), determinism (byte-identical runs,
  canonical order) and batch appends — not on a large read-speed gap. Correct the
  earlier report's framing (sota-dynamic § 2.1) in the synthesis.
- *A small container API costs little (1.16×).* Evidence for Everygraph's edge-map
  `Source` design: a multi-run source behind the same interface should cost little if
  the per-node merge is cheap.

**Safe claims and do-not-claim.** Safe: "In BYO (64 cores, GBBS algorithms), dynamic
containers ran 1.11–1.44× slower than CSR on average." Do not quote it against
compressed or out-of-core formats.

**Citation leads.** CPMA/F-Graph; SSTGraph; DHB; GBBS.

**Decision proposed.** adopt as the corrected evidence on read cost.
