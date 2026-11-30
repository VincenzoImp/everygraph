---
id: hu-2013-mgt
title: Massive Graph Triangulation
authors: Xiaocheng Hu, Yufei Tao, Chin-Wan Chung
year: 2013
venue: SIGMOD 2013
doi: 10.1145/2463676.2463704
record: crossref:10.1145/2463676.2463704
fulltext: http://islab.kaist.ac.kr/chungcw/InterConfPapers/sigmod13-triangle.pdf (author lab copy)
local: /home/tux/graphlab/papers/r2-kernels/2013-hu-mgt.pdf sha256:7ced2ad5062dcecbbbeaa297de534fc7731e7ba880c5330f1b80b8803139dbcb
read: full
read_parts: [§1–7, Algs. 1–3, Theorems 1–2, Tables 1–2, Figs. 8–9 (plots only)] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [shun-2015-triangles]
---
**Problem and contract.** Exact triangle listing in external memory with no assumption on the graph: O(E²/(MB) + K/B) I/Os, worst-case optimal for M ≥ |V|.

**How it works.** Orient by (degree, id); each iteration loads about cM out-edges (whole lists) into RAM; scan every N⁺(u); a triangle is reported in the iteration that holds its pivot edge; high-degree nodes pre-peeled.

**Results, with their conditions.** Single thread, 8 GB, HDD; graphs up to 1.34 B edges at M = 1 GB; MGT beat EM-CF, EM-NI, DGP and RGP by more than 10× in I/O and time in most cases (Fig. 8, plots only).

**Limits.** Sequential, HDD era, plots only.

**Takeaways for Everygraph.** #51's bounded-memory path maps onto the in-RAM kernel: chunks are contiguous id ranges of the oriented CSR that fit the budget; stream every N⁺(u) and merge with N⁺(v) for v in the chunk; Θ(m/M) passes; integer counts order-free (inference). Friendster: |E⁺| ≈ 1.8 B (about 7.2 GB at u32), so 4–5 passes at a 2 GB budget (arithmetic). Test: same count at 8 and 2 GB.

**Safe claims and do-not-claim.** Safe: the I/O bound as stated. Do not quote speed-ups as times.

**Citation leads.** Hu, Qiao, Tao TODS 2014 (counting); PDTL (2015).

**Decision proposed.** adopt as #51's out-of-core algorithm, as a chunked forward merge.
