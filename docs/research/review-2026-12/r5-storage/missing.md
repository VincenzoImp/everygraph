# r5-storage: sources not obtained

Each entry: what, where it can be downloaded, priority, why it matters, the part missing,
where we searched, the decision it blocks. The owner can download ACM and IEEE papers
from a browser; scripts get HTTP 403 there.

| # | Work | DOI and URLs | Priority | Why it matters, part missing | Searched | Blocks |
|---|---|---|---|---|---|---|
| 1 | Li, Kuo, "Amortized cost in graph reordering", SSDBM 2025 | 10.1145/3733723.3733730; https://dl.acm.org/doi/pdf/10.1145/3733723.3733730 (CC BY, behind ACM's bot wall) | found | break-even tables of BFS order against Gorder, RCM and degree orders; everything but the abstract | Unpaywall, Semantic Scholar, OpenAlex, arXiv, author site, Wayback | whether BFS order is the cheap compaction fallback before BP (m2-24) — **found 2026-12-01: owner download, read in full; see the card** |
| 2 | Cologni, Vigna, "Fast, parallel, and scalable differential graph compression", WAW 2026, LNCS pp. 97–111 | 10.1007/978-3-032-27193-8_7; https://link.springer.com/chapter/10.1007/978-3-032-27193-8_7 (paywall); https://hdl.handle.net/10278/5122651 (preprint, embargoed to 2027-06-30) | medium | the only numbers for BvCompZ, π codes and the hybrid Huffman on non-web graphs, and their random access; whole text | arXiv, Vigna's page, unimi AIR, IRIS unive, Unpaywall, Semantic Scholar, OpenAlex (429), web search | a webgraph-rs import path or compact tier (m2-15, m2-20); not the default codec |
| 3 | Chen, Chung, "Workload balancing via graph reordering on multicore systems" (Corder), IEEE TPDS 2022 | 10.1109/TPDS.2021.3105323; https://www.cs.nthu.edu.tw/~ychung/Journal/2022-IEEE-TPDS.pdf (403 to scripts) | found | per-kernel gains against the original order, reorder times | NTHU page, Semantic Scholar, OpenAlex, GitHub, author page | an optional m1-09 arm — **found 2026-12-01: owner download, read in full; see the card** |
| 4 | Chen, Chung, "Rebo: locality-aware graph processing via reordering and blocking", IPDPS 2026 | 10.1109/IPDPS65963.2026.00088 (IEEE only) | found | the whole paper; code read | Semantic Scholar, OpenAlex, author page, GitHub | an m1-09 arm (`hcf`) — **found 2026-12-01: owner download, read in full; see the card** |
| 5 | Zhang et al., FrontOrder, ICDE 2025; poster PPoPP 2025 | 10.1109/ICDE65448.2025.00258; poster 10.1145/3710848.3710895, https://dl.acm.org/doi/pdf/10.1145/3710848.3710895 | found | per-kernel tables and preprocessing time; code read (non-deterministic) | Unpaywall, Semantic Scholar, arXiv, author page | nothing (rejected on its code) — **found 2026-12-01: owner download, read in full; see the card** |
| 6 | Barik et al., vertex reordering empirical evaluation, IISWC 2020 | 10.1109/IISWC50251.2020.00031; OSTI 1755111 (no full text) | low | the whole paper | OSTI, WSU and PNNL pages, Semantic Scholar | nothing directly |
| 7 | Feng, Zhang, Chen et al., "Enabling efficient update on rule-based compressed graph", PACMMOD 4(1) 2026 | 10.1145/3786646; https://dl.acm.org/doi/pdf/10.1145/3786646 | found | updates on the rule form | OpenAlex, web search, author pages | nothing (rule tier is "monitor") — **found 2026-12-01: owner download, read in full; see the card** |
| 8 | Par-RCP, "Speeding-up graph algorithms via parallel randomized clique partitioning", IEEE TPDS 2026 | 10.1109/tpds.2026.3743036 | found | lossless bipartite-clique restructuring on which kernels run; the lead most likely to work on social graphs | OpenAlex (closed) | revisit of computational compression (synthesis § 3) — **found 2026-12-01: owner download, read in full; see the card** |
| 9 | "Space-efficient compact representations for graph analytics", ICDE 2025 | 10.1109/icde65448.2025.00255 | found | interval encoding with PageRank and triangles on the compact form | OpenAlex (closed) | same as 8 — **found 2026-12-01: owner download, read in full; see the card** |
| 10 | Then et al., "Evaluation of parallel graph loading techniques", GRADES 2016 | 10.1145/2960414.2960418; https://dl.acm.org/doi/pdf/10.1145/2960414.2960418 | found | loading techniques; cited by PG-Fuse | earlier review; ACM | nothing — **found 2026-12-01: owner download, read in full; see the card** |

**Resolved 2026-12-01.** The owner supplied an IEEE Xplore copy of Balaji–Lucia; the card now
points to `/home/tux/graphlab/papers/r5-storage/2018-balaji-reordering.pdf` (sha256 58425b7e…).
The course-page copy described below is no longer at its recorded path.

**Earlier note: a copy whose status needed a decision.** `balaji-2018-reordering` was read from
`/home/tux/graphlab/papers/r5-storage/2018-balaji-reordering.pdf`, found on a CMU course
page. It is an IEEE Xplore copy with a "CMU Libraries" licence stamp, so the course page
may not be an authorized distribution. DOI 10.1109/IISWC.2018.8573478; the authors' slides
are at https://bvignesh.github.io/papers/Reordering-IISWC18.pdf. The coordinator decides
whether to keep the copy or replace it with one the owner downloads.

| # | Work | DOI and URLs | Priority | Why it matters, part missing | Searched | Blocks |
|---|---|---|---|---|---|---|
| 11 | Wheatman, Burns, Xu, "Batch-parallel CSR", HPEC 2024 | 10.1109/HPEC62836.2024.10938461 (IEEE) | medium | batch updates on a CSR; whole text | Semantic Scholar (closed), Crossref | the merge cost of segments for m9-04 |
