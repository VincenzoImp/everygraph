# r1-ooc: sources not obtained

Searched on 2026-11-30 for every entry: the DOI page, the publisher's PDF URL, arXiv (API,
title and author queries), the authors' pages, OpenAlex (`open_access`, `locations`),
Semantic Scholar (`openAccessPdf`), GitHub (code), and a web search for other copies. All
of these are open access by licence, but the publisher's site blocks scripts: the ACM
Digital Library answers HTTP 403 (a bot check), and Springer answers a "Client Challenge"
page and redirects the PDF to `idp.springer.com`. The review does not bypass either. A
browser download by the owner is enough.

Store each file in `/home/tux/graphlab/papers/r1-ooc/` with the name given.

| Priority | Title | Authors, year | DOI | Download URLs | Why it matters, and the part missing | Decision it blocks | File name |
|---|---|---|---|---|---|---|---|
| 1 | Gem: Scalable Monotonic Graph Processing Beyond Billion-Scale on a Single Machine | Huan, Yang, Yang, Ma, Gu, Xi, Liu, Chen, Tian, 2025 (PACMMOD 3(6), art. 330) | 10.1145/3769795 | https://dl.acm.org/doi/pdf/10.1145/3769795 | the whole text: how the bounds are built, whether pruning is exact, which queries | #46's open item "bound-based pruning"; m7-03's point queries; § 6 item 7 of the synthesis | `huan-2025-gem.pdf` |
| 1 | A Survey of Large-Scale Out-of-Core Graph Processing | Xu, Wang, Cheng, Zhang, 2026 (CSUR 58(15)), CC BY | 10.1145/3838595 | https://dl.acm.org/doi/pdf/10.1145/3838595 | the taxonomy and the comparison tables; used to check the area's coverage | coverage criterion 2 of PROTOCOL.md (saturation) | `xu-2026-survey.pdf` |
| 2 | High-Performance Graph Processing on NVMe SSDs via Chunk-Based Representation and Access | Wang, Zong, He, Zhou, Chen, Li, Dang, 2026 (TOS), CC BY | 10.1145/3829357 | https://dl.acm.org/doi/pdf/10.1145/3829357 | the user-space asynchronous I/O and the hotness-aware chunk cache added since ATC'24, with their numbers | the cache policy for a resident fraction (synthesis § 2.4); #46's read-ahead | `wang-2026-chunkgraph.pdf` |
| 3 | Grafu: Unleashing the Full Potential of Future Value Computation for Out-of-core Synchronous Graph Processing | Yang, England, Li, Li, Yang, 2024 (ASPLOS) | 10.1145/3620665.3640409 | https://dl.acm.org/doi/pdf/10.1145/3620665.3640409 | the third design, whether results equal BSP bit for bit, the elevator order's evaluation | synthesis § 6 item 8 (future values: reject for now) | `yang-2024-grafu.pdf` |
| 3 | Kedagraph: memory-efficient out-of-core graph processing system with high applicability | Liao, Chou, Hsieh, 2026 (J. Supercomputing 82(9), art. 530), CC BY | 10.1007/s11227-026-08638-8 | https://link.springer.com/content/pdf/10.1007/s11227-026-08638-8.pdf ; https://link.springer.com/article/10.1007/s11227-026-08638-8 | Tables 2–3: the handoff's 107.74 s (KedaGraph) and 352.83 s (LUMOS) at 8 GB | only the check of a handoff number; nothing in the plan | `liao-2026-kedagraph.pdf` |
| 4 | Leveraging On-demand Processing to Co-optimize Scalability and Efficiency for Fully-external Graph Computation (Seraph, TOS) | Yang, Chen, Liang, Yang, 2025 (TOS 21(2), art. 11) | 10.1145/3701037 | https://dl.acm.org/doi/pdf/10.1145/3701037 | what the journal version adds to FAST'24 | #114 (fully external), deferred | `yang-2025-seraph.pdf` |
| 4 | RealGraph+ (WWW'23 Companion), user-space asynchronous I/O | named in the earlier review; record to be resolved | to resolve | https://dl.acm.org (search by title) | abstract only in the earlier review | none now | – |
| 3 | Scaling down to scale up: benchmarking single-machine graph processing frameworks in a hardware-constrained environment | 2025 (Computing, Springer) | 10.1007/s00607-025-01510-2 | https://link.springer.com/content/pdf/10.1007/s00607-025-01510-2.pdf | an independent reproduction of single-machine frameworks under memory limits; the anti-echo-chamber check (PROTOCOL.md coverage 2) | saturation of this area | `scaling-down-2025.pdf` |

Not missing (read elsewhere): ChunkGraph ATC'24, Seraph FAST'24, ACGraph (arXiv), LUMOS,
FlashGraph, GridGraph, Graphene, GraphMP, Mosaic, CAVE (authors' copy), the Blaze chapter
of Kim's dissertation; the DuckDB papers (authors' pages).
