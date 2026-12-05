---
title: Code F0's close found with no product caller is deleted or given one
milestone: F2 · Engine on every machine
labels: type:infra, area:foundations, P2, risk:low, size:S
---
**Goal.** Every public item and feature of the product crates has a product caller, or is deleted.

**Context.** F0's close ({{#f0-11-close}}, `docs/reports/F0.md`) left these, each named with its reason by `tools/unused_pub.py`:
- Public items only tests call: `unbounded`, `raw_bytes`, `is_clean`, `into_source`, `all_nodes`, `with_columns`; and `ScratchPool`, `zip_pieces`, `range_slices`, `verify_result`, `open_range`, `build`/`build_tuned`, `NUMERICS`/`LIBM_VERSION`.
- `AppendSink`, `BlockWriter` and `SpillLogs` have no product caller (the bound on written pages, branch `f2-33-written-pages-bounded`, may name one).
- The unused `frontier-counters` feature (about 210 lines).
- The whole-input text reader is not the product path, yet the text-reader spec times it.

**Acceptance criteria**
- [ ] Each item above is deleted, made crate-private for its tests, or given a product caller; `tools/unused_pub.py` lists none of them.
- [ ] The text-reader spec times the product path.
