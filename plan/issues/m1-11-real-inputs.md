---
title: Real-world inputs at billion scale: string ids, Parquet, compressed files
milestone: M1 · De-risking lab, round 2
labels: type:experiment, area:ingest, P1, risk:medium, size:M, lab-evidence
---
**Closed by the review of 2026-12.** Scope moved to {{#f2-06-ingest-product}}: the product ingest measured at Friendster scale on real input shapes (hex and URL-like ids; plain, gzip and zstd; Parquet once {{#m2-06-parquet-reader}} reads it), with DuckDB's relabelling as the like-for-like reference.

What still holds from this issue: parse-only reached 7–10 GB/s and gzip inflate was the bottleneck by 10–20× in the first lab (shared machine, exploratory); a pure-Rust parallel gzip decoder matches rapidgzip (r5 T7, `docs/research/review-2026-12/r5-storage/synthesis.md`). The "< 4 minutes at 16 GiB" target is dropped with the other numeric targets (REPORT § 8.2).
