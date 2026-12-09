---
title: The planner and the community table give the same figures on a 32-bit target, and a gate step tests them there
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P1, risk:medium, size:S, correctness
---
**Goal.** Every machine includes 32-bit ones (i686, wasm32): a plan made there is made without a panic and with the figures the same graph gives on 64-bit where they fit.

**Context**
- The second review of PR #872 ran the engine's tests on i686: on dev, 22 of 128 fail (`admission::` 3, `builds::` 12, `documents::` 1, `properties::` 5, `registry::` 1; among them `planner/cost.rs` `reader_bytes` and `everygraph-community`'s `table.rs` `slots`). The same graph's plans also differ between i686 and x86_64 by far more than the select samples (an undirected plan: 933,178,529,128 B against 1,355,259,602,777 B; not investigated). No gate step runs the engine's or community's tests on i686; the format's and the core's do.
- PR #872 refuses on a 32-bit target, before any allocation, a sequence part that a `usize` cannot count, while the format's sizing rules give the same size on every target; three sums of `represent.rs` saturate.

**Acceptance criteria**
- [ ] The engine's and community's tests pass on i686, and a plan's figures on i686 equal x86_64's where they fit, each failure fixed in the code (checked or saturating arithmetic where a figure can pass `usize`), not in the test
- [ ] The gate runs the engine's and community's tests on i686 as it runs the format's and the core's (`tools/gate.sh`, `docs/checks.md`)
- [ ] On a 32-bit target `merge` and `IndexBuilder::finish` refuse a part past 2^32 bits before they reserve or allocate its data part (today `merge` reserves first and would panic in its `to_usize(data_bytes)`, at about 4 GiB of input), and two comments are exact: the doc of `plans_count_an_index_too_long_for_a_32_bit_target` (about 272 B a node; the bit positions a 32-bit `usize` cannot count) and the reason in `encode_events` that its bytes fit a `usize` (the check of the fixes of PR #872)
- [ ] Every hashed dictionary build runs on a 32-bit target: `ids/table.rs` `index(hash.lo) & mask` panics there (fix: `index(hash.lo & widen(mask))`), and kernels' components `numbering` declares its holder at `size_of::<usize>()` (3,612 against 3,624 B on i686); then the gate's `i686-engine` step (PR #888's report; its patch is `f2-65-outside.patch` in the scratch area). A correctness finding

**Depends on** nothing.
