---
title: Remove the nextest retries of the two harness OOM tests
milestone: M3 · Engine and kernels
labels: type:infra, area:bench, P2, risk:low, size:S
---
**Closed by the review of 2026-12.** Done by PR #336: the nextest retries of the two harness OOM tests are removed. A new failure of either test without a code change goes to quarantine under CONTRIBUTING.md "CI" rule 8; {{#m3-21-flaky-heap-test}} owns flaky tests.
