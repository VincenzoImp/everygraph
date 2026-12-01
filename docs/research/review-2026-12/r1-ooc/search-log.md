# r1-ooc: search log

One row per query. Date 2026-11-30 unless said. "Kept" means added to queue.md as accepted
or pending.

## Pass 1 (query family: the named gaps and their open copies)

| Tool | Terms and filters | Hits | Kept | Why |
|---|---|---|---|---|
| curl, publisher PDF URLs | dl.acm.org/doi/pdf/10.1145/3769795, …/3829357, …/3838595; link.springer.com/content/pdf/10.1007/s11227-026-08638-8.pdf | 4 × blocked (HTTP 403; Springer client challenge) | 0 | bot walls; not bypassed; missing.md |
| WebFetch | dl.acm.org/doi/pdf/10.1145/3838595; link.springer.com/article/10.1007/s11227-026-08638-8 | 403; redirect to idp.springer.com | 0 | same |
| OpenAlex API, `works/doi:` | the four DOIs above | 4 | 4 | all open access by licence (bronze or hybrid CC BY); no repository copy (`any_repository_has_fulltext: false`) |
| Semantic Scholar API, `paper/DOI:` | the same four | 4 | 4 | `openAccessPdf` points only to the publisher |
| arXiv API | `ti:monotonic AND ti:graph AND ti:billion`; `au:Huan_C AND ti:graph`; `ti:survey AND ti:out-of-core AND ti:graph`; `ti:chunk AND ti:graph AND ti:SSD`; `ti:Seraph`; `au:Tsun-Yu_Yang`; `ti:Grafu`; `ti:Kedagraph` | 0 relevant (Seraph: two unrelated; Tsun-Yu Yang: MARS, DMG, Tideway) | 0 | no preprints of the gap papers |
| WebSearch | "Gem Scalable Monotonic Graph Processing Beyond Billion-Scale on a Single Machine pdf" | 9 | 1 | only the ACM page; author's list at cs.nju.edu.cn/gurong (no PDF link) |
| WebSearch | "Grafu future value computation out-of-core synchronous graph processing ASPLOS 2024 pdf" | 10 | 1 | ACM page, ResearchGate "request PDF"; first author's page has no PDF |
| WebSearch | "Seraph vertex-centric graph processing beyond memory Transactions on Storage 2025 Tsun-Yu Yang" | 10 | 1 | found the TOS version (10.1145/3701037) |
| WebSearch | "Kedagraph memory-efficient out-of-core graph processing system with high applicability" | 10 | 1 | NCKU research portal: abstract only, no file |
| GitHub search (`gh search repos`) | "Grafu graph"; "Gem monotonic graph out-of-core"; "ChunkGraph"; "Kedagraph"; "Seraph graph fully-external"; "LUMOS graph" | no relevant repository | 0 | no code |
| OpenAlex search, from 2025-01-01 | "graph processing NVMe SSD asynchronous I/O" | 397 | 0 new | ChunkGraph TOS and ACGraph already known; the rest are vector search, GNN, LLM serving: out of scope |
| OpenAlex search, from 2025-01-01 | "out-of-core graph processing"; "semi-external graph processing SSD" | HTTP 429 (rate limit) | – | to repeat in pass 2 |

## Code and documents read

| Source | What | Where |
|---|---|---|
| DuckDB, `git clone --depth 1` | `16b8f5f14f8b29c274f8f79a7970d17c27d85c67`, MIT | `/home/tux/graphlab/scratch/competitors/duckdb`; card `duckdb-2026` |
| DataFusion, GitHub API (two files) | `datafusion/execution/src/memory_pool/pool.rs`, `mod.rs` @ a2648db769963ba033347ab1e77a28289ebb2e8e, Apache-2.0 | `/home/tux/graphlab/scratch/competitors/datafusion-files`; synthesis § 3 |
| Semantic Scholar Graph API | `paper/DOI:`, `paper/ARXIV:`, `paper/search/match` for the 25 cards' records; OpenAlex returned HTTP 429 at the same time | references.bib |
| duckdb.org | memory-management post (2024-07-09); OOM guide (docs 2.0) | card `duckdb-2026` |
| Everygraph | `bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl`; `bench/specs/semi-external.toml`; `crates/everygraph-kernels/src/edge_map/compressed_stream.rs`; `examples/edge_map_bench.rs`; `planner/cost.rs`; `run.rs`; `degrees.rs`; `pagerank.rs`; `everygraph-core/src/memory.rs`, `block_cache.rs`; `everygraph-io/src/file.rs`; `79446ebc88b2:lab/b1-core` (`extmem.rs`, `results/*.jsonl`); issues #46, #296, #22, #240, #60, #178 | synthesis § 1 |

## Citation graph

| Run | Seeds | Hops | Keywords | Output | Notes |
|---|---|---|---|---|---|
| citegraph run 1 | `citegraph/seeds.txt` (24: the gap papers, the core systems, DuckDB's papers, vmcache, TriCache, CLIP, dynamic shards) | 2 | out-of-core, external, SSD, semi-external, graph processing, cache, memory budget, I/O, NVMe, spill, buffer | none: stopped after 34 minutes with no output file | OpenAlex's keyless daily budget for this IP was spent (HTTP 429 on most pages, `citegraph/run1.log`). Stopped by me on the coordinator's instruction. **Pending:** the coordinator runs the graph passes once a key is in place; the seeds file is ready |

| citegraph run 2 (coordinator) | `/home/tux/graphlab/review-2026-12/citegraph/r1-ooc-seeds.txt` (the same 24 seeds) | 2 | as run 1 | `/home/tux/graphlab/review-2026-12/citegraph/r1-ooc-seeds.tsv`, 400 candidates | run by the coordinator with the owner's key on 2026-11-30; triaged in queue.md (checkpoint 2): about 35 accepted to read, the rest deferred, routed or rejected by group with reasons |

## Checkpoint 2 reading (2026-11-30)

| Tool | What | Result |
|---|---|---|
| `pdftotext` on local copies | GraphMP (arXiv v2), FlashGraph (FAST'15), Kuiper'24 (ICDE), Crotty'22 (CIDR), Didona'22 (SYSTOR) | read in full; cards updated or created |
| `found.tsv` and `papers/found/` | the coordinator's found PDFs | two relevant: Chou and DeWitt 1986, Pang et al. 1993 (queue.md) |
| `papers/owner-downloads/` | checked at the start and the end | only `LINKS.html` and `LINKS.txt`; no PDF of this area yet |
| Semantic Scholar API | `paper/DOI:10.1145/3534056.3534945` | record for Didona'22 |
| Semantic Scholar, OpenAlex, DBLP | the record for Crotty'22 | HTTP 429 (S2), daily budget spent (OpenAlex, keyless), bot check (DBLP); record pending, data from the paper |

## Pass 2

Not done in checkpoints 1 and 2. Planned query families (different from pass 1): by technique
("partial residency", "edge cache", "static cache graph", "buffer pool graph analytics",
"cost model I/O mode graph", "page cache overhead direct I/O"), by venue sweep (FAST, ATC,
EuroSys, SIGMOD, VLDB, ICDE, SC, PPoPP, TPDS, TOS, 2023–2026), and forward snowball of
FlashGraph, GraphMP, Blaze, CAVE, ACGraph and DuckDB's two papers through Semantic Scholar.

## Checkpoint 3 reading (2026-11-30)

| Tool | What | Result |
|---|---|---|
| `papers/owner-downloads/` | checked at the start (only `LINKS.*`) and after the coordinator's message (26 PDFs) | 7 for this area copied to `papers/r1-ooc/` and read in full: Gem, survey, Grafu, ChunkGraph TOS, KedaGraph, TurboGraph++, Scaling down |
| `papers/found/` and `found.tsv` | Chou–DeWitt 1986, Pang'93 (PPHJ) | image-only scans; `tesseract` is not installed, so no OCR (missing.md). `pdftoppm` exists |
| curl, USENIX | `atc20-papagiannis.pdf` (FastMap) | obtained |
| curl, CIDR | `cidrdb.org/cidr2015/Papers/CIDR15_Paper20.pdf` | obtained (the case against specialized engines) |
| WebSearch | Pearce SC'10 PDF; Papon thesis; TurboGraph KDD'13; Aquila | Pearce: LLNL HavoqGT page links `parasol.tamu.edu` (host down) → Wayback copy obtained; Papon: ICDE'24 PhD-symposium paper on the author's page; TurboGraph: no open copy (missing.md); Aquila: ACM 403, read as Chapter 5 of the author's PhD thesis (`tpapagian.github.io`) |
| Semantic Scholar API | records for Pearce, TurboGraph++, NXgraph, COST, Aquila, Papon | 6 records; the rest HTTP 429 (records marked pending, data from the papers) |
| Crossref API | G-Store, Pearce DOIs | `10.1109/sc.2016.70`, `10.1109/sc.2010.34` |
| `pdftotext` (with `-layout` for tables) | the 22 works read in full this round (list in synthesis § 11) | cards created or upgraded to `read: full` |

## Pass 2 (second query family)

Run as a citation-and-survey pass instead of the keyword sweep planned in checkpoint 2: the
CSUR survey's taxonomy (Fig. 1, Tables 1–6) and the reference lists of the works read this
round. New candidates and their decisions are in queue.md ("Checkpoint 3: new candidates").
The keyword sweep by venue (FAST, ATC, EuroSys, SIGMOD, VLDB, ICDE, SC, 2023–2026) was not
run; the survey covers those venues up to 2025.
