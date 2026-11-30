---
title: Leiden: segmented per-level columns and quotient graphs (D2)
milestone: M4 · Communities and hierarchy
labels: type:feature, area:community, P2, risk:medium, size:M
---
**Closed by the review of 2026-12.** Scope moved to {{#f1-03-node-array}}. The review measured the segment question (r8 E1, `docs/research/review-2026-12/REPORT.md` § 5.1): one segment as large as needed on 64-bit native targets, 1 GiB segments only on wasm32. Leiden's per-level columns and quotient arrays move to the one per-node array type there; no Leiden-specific segmented source is built.
