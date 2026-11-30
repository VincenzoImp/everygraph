---
title: Product ingest measured on Friendster and real inputs, and its gaps to the best loaders
milestone: F2 · Engine on every machine
labels: type:feature, area:ingest, P0, risk:medium, size:L, lab-evidence
---
**Goal.** A measured product build of Friendster and of real inputs (text with integer, hex and string ids; gzip; Parquet), under a budget: time, bytes read and written, peak memory and identical output. Then close the gaps the profile shows.

**Context**
- Promise 1 ("a file becomes a graph") has no product measurement on Friendster (REPORT § 4.5). m2-08's three byte criteria closed without evidence (audit D-23).
- The `.eg` freeze ({{#m2-36-format-freeze}}) writes its corpus with the product ingest; this measurement comes before it, so the frozen format is the one a measured ingest writes.
- Build gaps (PR #215, exploratory): lj 1.30–1.84 s, orkut 5.7–6.2 s. Profile on orkut: parsing twice 26%, finishing buckets 18%, dictionary collection 13%, shared atomic item counts 11%, id look-ups 10%, scatter 12%. The build's column items carry every column and send values through scratch files even when the build is in RAM (PR #269 review).
- Ids: 3.6 B mappings in 34–37 s official (`bench/results/id-dictionary/20261125T220117Z-c855fdd77cf9.jsonl`); a speed-up is optional (from m2-25).
- Real inputs (from m1-11): hex and string ids, Parquet ({{#m2-06-parquet-reader}}) and gzip at scale were never run through the product.
- A pure-Rust parallel gzip decoder matches rapidgzip (review r5 T7). Sorted in-lists by a stable scatter avoid a sort (r5 T22). Published loader numbers do not measure our output contract (r5 T20), so comparisons state what each loader produces.
- The transpose gap is in {{#f2-05-kernel-gaps}}.

**Design.** Production loaders (DuckDB's CSV reader, Polars, rapidgzip) parse once in parallel blocks and keep values in memory when they fit. Simplest form:
- one parse of the text where the dictionary allows it; values kept in memory when the build fits; only the declared columns carried;
- parallel gzip decompression as an arm, kept if the interleaved A/B shows a gain on a compressed input;
- in-lists by a stable scatter that writes them sorted.
The F0 rework of ingest ids (sort-based mapping against the dictionary and perfect hash, REPORT § 6.13) decides the id path; this issue measures what ships.

**Acceptance criteria**
- [ ] A harness spec `ingest-product` builds Friendster, twitter-2010 and one graph with string ids from text, and one gzip and one Parquet input, under `MemoryMax` at two budgets; rows record time, bytes read and written, peak, and the output hash. The output is identical across budgets and 1 and 16 threads, and `verify --deep` accepts it.
- [ ] m2-08's byte criteria re-checked on these rows and recorded.
- [ ] Each build item above is kept or dropped on an interleaved A/B, recorded in the pull request.
- [ ] A like-for-like comparison with the best known loader for the same output (CSR with an id map), stating what each tool writes and whether it syncs; each gap has its cause and an issue.

**Depends on** {{#m3-28-ingest-first-pass}}, {{#m2-06-parquet-reader}}
