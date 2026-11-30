---
title: M2 epic: format and ingest
milestone: M2 · Format and ingest
labels: type:epic, area:format, P0
---
**Closed by the review of 2026-12.** Scope moved to {{#f1-00-epic}} and {{#f2-00-epic}}. M2 closes as history (`docs/research/review-2026-12/REPORT.md` § 9).

Where the open children went:
- F1: {{#m2-18-portability-lint-shared}}, {{#m2-33-signed-integer-ids}}, {{#m2-36-format-freeze}}
- F2: {{#m2-06-parquet-reader}}, {{#m2-13-preflight-resume}}, {{#m2-14-verify}}, {{#m2-19-allocator-policy}}, {{#m2-29-fault-injection-io}}, {{#m2-30-fuzz-ci}}
- G: {{#m2-32-large-sections}}
- F5: {{#m2-37-columns-by-position}}
- 0.x Scale: {{#m2-15-webgraph-feature}}, {{#m2-17-zstd-fast-path}}
- 0.x Analytics: {{#m2-24-bp-ordering}}
- Research: {{#m2-20-archival-codec}}
- Closed: {{#m2-25-id-mapping-staged}} (target met), {{#m2-31-cleanup-audit}} (into {{#f0-10-tests}} and {{#f0-11-close}})

The last exit criterion (Friendster ingest times, a hex-id input in under 4 minutes) had no product measurement. The product ingest on Friendster is measured in {{#f2-06-ingest-product}}, against the best known loader, without a numeric target (REPORT § 8.2).
