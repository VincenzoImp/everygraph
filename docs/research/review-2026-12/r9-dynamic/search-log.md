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

## Pending passes

- OpenAlex citation-graph pass (row 2): pending on the coordinator's key.
- Second search pass with a different query family (keyword search on arXiv and
  Crossref with adjacent-community terms: "history independent data structure",
  "sliding window aggregation", "bitemporal", "row lineage", "dynamic map layout"):
  planned after the frontier of pass 1 is read.
