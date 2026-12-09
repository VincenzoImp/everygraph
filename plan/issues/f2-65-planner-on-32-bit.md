---
title: The planner and the community table give the same figures on a 32-bit target, and a gate step tests them there
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P1, risk:medium, size:S, correctness
---
**Goal.** Every machine includes 32-bit ones (i686, wasm32): a plan made there is made without a panic and with the figures the same graph gives on 64-bit where they fit.

**Context**
- The second review of PR #872 ran the engine's tests on i686: on dev, 5 of 7 `properties::` tests fail in `planner/cost.rs` `reader_bytes` and in `everygraph-community`'s `table.rs` `slots`. No gate step runs the engine's or community's tests on i686; the format's and the core's do.
- PR #872 made the format's sizing rules refuse a part of 2^32 bits on a 32-bit target, and saturated the two sums of `represent.rs` that read that refusal.

**Acceptance criteria**
- [ ] The engine's and community's tests pass on i686, each failure fixed in the code (checked or saturating arithmetic where a figure can pass `usize`), not in the test
- [ ] The gate runs the engine's and community's tests on i686 as it runs the format's and the core's (`tools/gate.sh`, `docs/checks.md`)

**Depends on** nothing.
