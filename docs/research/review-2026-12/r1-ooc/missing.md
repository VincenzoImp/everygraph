# r1-ooc: sources not obtained

Searched on 2026-11-30 for every entry: the DOI page, the publisher's PDF URL, arXiv, the
authors' pages, OpenAlex, Semantic Scholar (`openAccessPdf`), and a web search. The ACM
Digital Library answers HTTP 403 to scripts and Springer a "Client Challenge"; the review
does not bypass either. A browser download by the owner is enough.

Store each file in `/home/tux/graphlab/papers/r1-ooc/` with the name given.

**Obtained since checkpoint 2** (owner download, 2026-11-30; now read in full): Gem, the CSUR
survey, ChunkGraph TOS, Grafu, KedaGraph, TurboGraph++, "Scaling down to scale up". Pearce
SC'10 (Wayback copy of the authors' PDF), FastMap ATC'20 (USENIX), the CIDR'15 paper, and
Papon's ICDE'24 PhD-symposium paper (author's page) were fetched directly.

| Priority | Title | Authors, year | DOI | Download URLs | Why it matters, and the part missing | Decision it blocks | File name |
|---|---|---|---|---|---|---|---|
| 3 | TurboGraph: A Fast Parallel Graph Engine Handling Billion-scale Graphs in a Single PC | Han, Lee, Park, Lee, Kim, Kim, Yu, 2013 (KDD) | 10.1145/2487575.2487581 | https://dl.acm.org/doi/pdf/10.1145/2487575.2487581 ; DGIST repository https://scholar.dgist.ac.kr/handle/20.500.11750/6104 (no file found) | the whole text: pin-and-slide, its buffer manager and overlap of I/O and compute on SSD (the earliest single-machine SSD design; NXgraph and the survey describe it second-hand) | none now; confirms H2 and § 2 from the original | `han-2013-turbograph.pdf` |
| 4 | Leveraging On-demand Processing to Co-optimize Scalability and Efficiency for Fully-external Graph Computation (Seraph, TOS) | Yang, Chen, Liang, Yang, 2025 (TOS 21(2), art. 11) | 10.1145/3701037 | https://dl.acm.org/doi/pdf/10.1145/3701037 | what the journal version adds to FAST'24 | #114 (fully external), deferred | `yang-2025-seraph.pdf` |
| 4 | Memory-mapped I/O on steroids (Aquila), EuroSys paper | Papagiannis, Marazakis, Bilas, 2021 | 10.1145/3447786.3456242 | https://dl.acm.org/doi/pdf/10.1145/3447786.3456242 | the Ligra (graph) experiment, which is not in the thesis chapter that was read | none (Aquila needs a library OS; rejected for the product) | `papagiannis-2021-aquila.pdf` |
| 4 | Partially preemptible hash joins | Pang, Carey, Livny, 1993 (SIGMOD) | 10.1145/170035.170051 | local scan `/home/tux/graphlab/papers/found/10_1145_170035_170051.pdf` (image only) | the text: the scan has no text layer and `tesseract` is not installed on this host, so it was not OCRed; a text PDF or an OCR pass is needed | § 3 (operators that give memory back); the memory-adaptive sort of the same authors was read in full | `pang-1993-pphj.pdf` (a text version) |
| 4 | An evaluation of buffer management strategies for relational database systems (Algorithmica version) | Chou, DeWitt, 1986 | 10.1007/BF01840450 | local scan `/home/tux/graphlab/papers/found/10_1007_BF01840450.pdf` (image only) | same OCR problem; the VLDB'85 version (DBMIN) was read in full by r11 (`chou-1985-dbmin`), which covers the model | none | – |
| 4 | RealGraph+ (WWW'23 Companion), user-space asynchronous I/O | named in the earlier review; record to be resolved | to resolve | https://dl.acm.org (search by title) | abstract only in the earlier review | none now | – |

Not missing (read elsewhere): ChunkGraph ATC'24, Seraph FAST'24, ACGraph (arXiv), LUMOS,
FlashGraph, GridGraph, Graphene, GraphMP, Mosaic, CAVE (authors' copy), the Blaze chapter of
Kim's dissertation; the DuckDB papers (authors' pages); DBMIN VLDB'85 (r11).
