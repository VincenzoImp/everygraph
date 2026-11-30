---
title: Research: which records stay resident for frontier kernels
milestone: Research
labels: type:experiment, area:engine, P2, risk:medium, size:M
---
**Goal.** Decide, by measurement on our compressed records, which records a frontier kernel (BFS, SSSP, k-hop, active-set kernels) should keep resident when only part of the graph fits. This track may end with "not worth it".

**Context**
- For whole scans, which records stay resident does not change the bytes, only how many (ACGraph Fig. 2, ChunkGraph). F2 builds residency for scans by f* = max(0, 1 − C·B/S) ({{#f2-01-read-mode-residency}}; REPORT § 6.8 step 3).
- For frontier kernels the evidence disagrees (r1 T11, corrected by full reads): Basc found degree-based picks worse than its page-utility pick (GVS, ATC'19 Fig. 6); IOE-Order reports degree bins winning (partial read); ChunkGraph and ACGraph keep lists of degree ≤ 2 with the index, which removes I/O for the most numerous nodes at almost no memory cost.
- REPORT § 6.6 open item: which records stay resident for frontier kernels.
- Sources change bytes, never results (D14), so any resident set is one more source for the oracle's cross-source check.

**Design**
- Production practice: buffer managers with access statistics (DuckDB, LeanStore) against static picks; the research systems above.
- A lab `Source` that wraps the compressed stream and a pinned set of resident records behind the same `scan` (r1 § 2.4).
- Three resident sets at the same bytes: tiny lists (degree ≤ 2), high-degree bins, a GVS-like page-utility pick. BFS and SSSP from 64 seeded sources on orkut, twitter-sym, Friendster, roadNet-CA and a web graph of the matrix, at three budgets.
- Counts first (bytes read per traversal), then interleaved times.

**Acceptance criteria**
- [ ] A result file with bytes read and time per set, graph and budget; hashes equal across sets.
- [ ] A go/no-go note naming the pick, or "no pick beats the scan residency"; a go opens a product issue.

**Depends on** {{#f2-01-read-mode-residency}}, {{#m8-08-release}}
