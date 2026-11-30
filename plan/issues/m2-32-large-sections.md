---
title: Index and .events sections built and checked in bounded memory, for graphs past 0.5 B nodes
milestone: G · Graphalytics
labels: type:feature, area:format, P1, risk:medium, size:M
---
**Goal.** The build writes the index and the `.events` section of an adjacency, and checks them, without one heap allocation of the whole section. Graphs at Graphalytics scale (graph500-30, about 2^30 nodes) build and verify under a budget.

**Context**
- Three things are one contiguous heap allocation each (review of PR #215): the index (`IndexBuilder::finish` builds both Elias–Fano sequences and `AdjacencyIndex::write()` returns one `Vec<u8>`, `crates/everygraph-format/src/adjacency/index.rs` l. 91); the `.events` section (`encode_events` returns one vector); and `build::check`, which reads the whole index and `.events` into memory.
- The index passes 1 GiB at about 0.57 B nodes (D-22, arithmetic: about 15 bits per node over both sequences). The old text of this issue used 2 GiB; the limit that applied was D2's 1 GiB.
- With the segment rule of ADR 0002 as amended with the review (one segment as large as needed on 64-bit native targets, 1 GiB segments on wasm32; {{#f0-02-one-node-array}}, {{#f1-03-node-array}}), a large array is allowed on 64-bit native targets, but it must come from the page backend and be reserved in the ledger, not from a `Vec` on the heap.
- Graphalytics needs graph500-30 (REPORT § 9.2).

**Design.** The index and `.events` sequences are built into arrays reserved in the ledger, with the workspace segment rule, and written to their section piece by piece (low part, then high part), with no second whole copy. `check` verifies them through the section's `ByteSource` in bounded pieces. The byte layout does not change; if the `.eg` freeze ({{#m2-36-format-freeze}}) decides a layout change for large indexes, it is made there first.

**Acceptance criteria**
- [ ] A test with a small segment size crosses segment ends in both sequences and writes bytes identical to today's writer
- [ ] Under a counting accountant, no allocation of the build or of `check` is outside the ledger; the build's peak is within its plan (a test)
- [ ] A generated graph above 2^30 nodes builds and passes `verify --deep` under a stated budget (`systemd-run --user --scope -p MemoryMax=… -p MemorySwapMax=0`)

**Depends on** {{#f1-03-node-array}}, {{#m2-36-format-freeze}}
