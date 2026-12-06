---
title: verify reserves the buffers that hash sections it cannot map
milestone: F2 · Engine on every machine
labels: type:feature, area:format, P2, risk:low, size:S
---
**Goal.** `verify` holds no buffer outside its reservations when its source has no slice.

**Context.** From a source that cannot be mapped, `hash_range` in `crates/everygraph-format/src/container/read.rs` uses 1 MiB per thread before any reservation. The counting-allocator test of {{#f1-28-reservations-against-counting-allocator}} (PR #637, `crates/everygraph-format/tests/heap.rs`) allows for it.

**Moved.** The build does not plan the column-digest phase of `seal` before any work: at most `2 × layout + 8192 × width + 1040` bytes per column (PR #644).

**Design.** Reserve the hash buffers with the call's other holders, sized by the thread count, and remove the allowance from the test.

**Acceptance criteria**
- [ ] `every_sizing_rule_covers_the_heap_it_sizes` passes for an unmapped `verify --deep` with no allowance for the hash buffers
- [ ] The plan of `verify` names the holder
- A build's plan counts the column-digest phase of `seal`: moved to {{#f1-39-ingest-holds-what-it-plans}} (2026-12-06)

**Depends on** {{#f1-28-reservations-against-counting-allocator}}
