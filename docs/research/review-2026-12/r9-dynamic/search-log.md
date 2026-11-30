# r9-dynamic: search log

Every query: tool, date, terms, filters, hits, kept, why.

| # | Date (UTC) | Tool | Query or seeds | Filters | Hits | Kept | Why / notes |
|---|---|---|---|---|---|---|---|
| 1 | 2026-11-30 13:45 | local | `/home/tux/graphlab/papers/dynamic/` (34 PDFs from the review of 2026-11-25) and `docs/research/sota-dynamic.md` | — | 34 | 34 | Starting set; each gets a card with its own read depth. |
| 2 | 2026-11-30 13:45 | citegraph.py (OpenAlex) | `citegraph/seeds.txt` (29 seeds), `--hops 2` | keywords: dynamic graph, streaming graph, temporal graph, evolving graph, incremental, snapshot, graph storage, LSM, versioned, time-respecting, batch-dynamic, dynamic community, mental map, update | 0 | 0 | HTTP 429: the keyless OpenAlex budget for this IP was spent. **Pass pending**: the coordinator runs it when a key is in place (brief, "OpenAlex budget"). |
| 3 | 2026-11-30 13:48–15:00 | `citegraph/s2graph.py` (Semantic Scholar, one request per 1.2 s, cached) | same 29 seeds; 27 resolved (GraphOne and one title unresolved by S2 title match) | same keywords; 2 hops, 25 best hop-1 candidates expanded | 5,710 candidates | top 500 written to `citegraph/s2-hop2.tsv` | Substitute for row 2. Triage in queue.md: rule on title, then overrides by hand. |
| 4 | 2026-11-30 | Crossref API (`query.bibliographic`) | titles of carded works | rows=2 | — | — | DOIs and authors for `record:`; two DOIs from memory were wrong and were corrected (Delta-screening, KickStarter proceedings). |
| 5 | 2026-11-30 | Unpaywall API | DOIs of GraphBolt, DZiG, KickStarter, RisGraph, Ingress, DBSP, LLAMA | — | 7 | 2 OA (RisGraph, DBSP on arXiv) | Others fetched from authors' pages (Vora at SFU) or PVLDB; LLAMA closed (code read instead). |
| 6 | 2026-11-30 | arXiv API, vldb.org volume pages | Holme 1108.1780, Latapy 1710.04073, Casteigts 1012.0009, Wu PVLDB 7 p721, AeonG, TVA, Kairos, BIC, Layph, GraphZeppelin, bitemporal TPGM+; PVLDB vol 10/17/18 page lists | — | 15 | 15 | Open copies. Two blocked by anti-bot walls (HAL, Edinburgh): see missing.md. One PVLDB download truncated twice (window-based monotonic analytics): retry. |
| 7 | 2026-11-30 | GitHub (gh api, shallow clones) | apache/iceberg `format/spec.md`, delta-io/delta `PROTOCOL.md`, goatdb/llama, Pometry/Raphtory | — | 4 | 4 | Adjacent community (table formats) and code of systems whose papers are closed or short. |
| 8 | 2026-11-30 | Crossref API (`query.bibliographic`, rows 8) via `xsearch.py` | pass 2, adjacent query families: "history independent data structures"; "anti-persistence history independent"; "temporal graph compressed representation"; "compact data structures temporal graphs"; "LSM-tree compaction design space"; "versioned dataset content-addressed merkle database"; "dynamic graph drawing large graphs stability online"; "reproducibility streaming graph processing evaluation" | — | 64 | 5 accepted, 3 missing, 2 pending | Different family from pass 1 (adjacent communities and a negative/reproduction query). New techniques found: history-independence vocabulary for A3/R1, the four LSM compaction primitives. No new technique that changes R1–R8. |
| 9 | 2026-11-30 | Unpaywall, vldb.org volume pages, USENIX, authors' pages | pass-1 frontier: PVLDB 17 (p4799 Khan, p3003 Zhang), 18 (p1509 Miao), 10 (p877 Then); ATC 2021 Vaziri; arXiv 2102.11169, 1912.12740, 1207.5777, 1509.08960, 1709.08350, 2212.11935, 2305.05055; CIDR 2013; PVLDB 4 and 6 | — | 18 | 17 | One download truncated twice and fetched on the third try (Zhang, PVLDB 17 p3003). Naiad (SOSP 2013): Microsoft and CMU URLs gave HTML; listed missing. |
| 10 | 2026-11-30 | GitHub search via the code | Everygraph's own code for the reservations | — | — | — | Required bit 0 and kind 6 refused on read and never written (`container/read.rs:429–436`, `write.rs:182–184`, `mod.rs:84–88`); graph identity used as the session and result key (`everygraph-kernels/src/run.rs:436, 490, 970`). |
| 11 | 2026-11-30 | S2 cache (abstracts) | re-inspection of 8 near-miss rows (TeGraph, Grace, TgStore, Clock-G, AFaVS, Pensieve, IncBoost, Postmortem PageRank) | — | 8 | — | Anti-echo check. One rejection was wrong (TeGraph is a temporal path engine, not GPU); two rows raised to priority frontier (Postmortem PageRank, AFaVS). The rule-based triage is too coarse for "temporal ... engine" titles; the remaining rule rejections of that kind should be re-read when the frontier is expanded. |

## Pending passes

- OpenAlex citation-graph pass (row 2): pending on the coordinator's key.
- Second search pass: done (row 8). A third pass, snowballing one hop from the five most
  relevant works (LSMGraph, BYO, GraphBolt, RisGraph, Iceberg row lineage) through the
  OpenAlex graph, is pending with the OpenAlex pass.
