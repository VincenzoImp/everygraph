---
title: Untracked heap slopes in k-hop, SSSP, verify and cached Leiden
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P1, risk:low, size:S
---
**Goal.** Each of four operations that the nightly search flagged holds no heap outside the ledger that grows with the nodes, or the flag is shown to be noise of the search and the search is fixed.

**Context.** The nightly no-OOM search on commit 3ca779a7 reported slopes just above its limit of 1.0 B per node: k-hop on a mapped graph 1.64, SSSP on a mapped graph 1.06, `verify` 1.13, Leiden with the cache 1.19 (CI runs 46003959049, 46143975098; audit D-02, note 5). The same commit passed the next night, so the check was not repeatable; {{#m3-10-no-oom-ci}} makes it repeatable.

**Design.** For each operation: replay with the repeatable search at three sizes; if the slope holds, reserve or remove the allocation; if not, record why the search flagged it.

**Acceptance criteria**
- [ ] The text reader holds heap in proportion to what it decodes on damaged zstd input: a 34-byte frame with the dictionary-id flag set holds 2.3 MB with 0 rows today, a valid 22-byte file 10 KB (found by the fuzz heap bound, PR #515).
- [ ] The column reader holds no fixed ~16.7 KB per batch for 1-row batches (255 batches hold 4.27 MB today; PR #515).
- [ ] One checkbox per operation in the pull request with its recipe, the slope before and after, and the cause.
- [ ] The nightly search passes on these four operations.

**Depends on** {{#m3-10-no-oom-ci}}
