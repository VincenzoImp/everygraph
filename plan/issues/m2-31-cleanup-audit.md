---
title: M2 cleanup: code size, duplicated helpers and a test audit
milestone: M2 · Format and ingest
labels: type:infra, area:engine, P1, risk:low, size:M
---
**Closed by the review of 2026-12.** Scope moved to {{#f0-10-tests}} and {{#f0-11-close}}.

- The mutation audit of core, format, io and ingest, the test helpers moved to one support module, and tests placed by CLAUDE.md § 6: {{#f0-10-tests}}, for every product crate.
- The unused public functions found by sweep #327, the duplicated helpers, the three buffers marked `TODO(#200)`: {{#f0-11-close}}.
- The allocation lints for `everygraph-format` and `everygraph-ingest`: {{#m2-18-portability-lint-shared}}, with the other workspace lints.
- `lab/` prototypes with a production counterpart: {{#f0-09-lab}}.
- The size targets per crate are dropped: the review sets no line limits; simplicity is judged per module by the simplification pass (REPORT § 6.13).
