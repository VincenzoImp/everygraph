---
title: Code F0's close found with no product caller is deleted or given one
milestone: F2 · Engine on every machine
labels: type:infra, area:foundations, P2, risk:low, size:S
---
**Goal.** Every public item and feature of the product crates has a product caller, or is deleted.

**Context.** F0's close ({{#f0-11-close}}, `docs/reports/F0.md`) left these, each named with its reason by `tools/unused_pub.py`:
- Public items only tests call: `unbounded`, `raw_bytes`, `is_clean`, `into_source`, `all_nodes`, `with_columns`; and `ScratchPool`, `zip_pieces`, `range_slices`, `verify_result`, `open_range`, `build`/`build_tuned`, `NUMERICS`/`LIBM_VERSION`.
- `AppendSink`, `BlockWriter` and `SpillLogs` have no product caller: only doc links in `crates/everygraph-io/src/{mmap,claim,written}.rs`, the re-export in `crates/everygraph-io/src/lib.rs` and `crates/everygraph-io/tests/all/conformance.rs`. {{#f2-33-written-pages-bounded}} closed without naming one: delete them or make them crate-private.
- The whole-input text reader is not the product path, yet the text-reader spec times it.

**Acceptance criteria**
- Merged into {{#f2-99-close}}'s cleanup pass on 2026-12-08: the items still without a product caller
- Merged into {{#f2-99-close}}: what `tools/unused_pub.py` misses
- Merged into {{#f2-99-close}}: the text-reader spec on the product path
