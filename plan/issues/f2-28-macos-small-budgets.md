---
title: PageRank on macOS stays inside small budgets
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P1, risk:medium, size:S
---
**Goal.** The validation matrix's macOS cells keep the guarantee at small budgets, or each failure has a cause and an issue (ADR 0030).

**Context.** The matrix report (red in 30 of 30 runs, sweep of 2026-12-01, PR #571) finds 10 broken guarantees on macOS: PageRank with buffered reads at budgets of 48–56 MiB has a peak resident size of 52–66 MiB. On macOS the budget is measured, not enforced (no cgroup); the resident size there includes the pages of the mapped file (PR #546 found macOS over budget only from mapped pages). The question is whether the cells count memory the budget does not cover (file pages the system can drop) or a real excess.

The known-failures list of the matrix report is `[[known]]` in `bench/matrix.toml` ({{#f1-26-scheduled-failures-seen}}, PR #634); when this issue closes, its entry goes. On PR #616 (2026-12-05) the broken cells were 19: PageRank and WCC on com-youtube, web-google and roadnet-ca, peaks resident 0–18 MiB over budgets of 31–81 MiB.

**Acceptance criteria**
- [ ] For each broken cell of the newest matrix report (19 on PR #616: PageRank and WCC on com-youtube, web-google and roadnet-ca): the share of file-backed and anonymous pages at the peak (macOS `task_info` or `footprint`), and whether the anonymous part is within the budget.
- [ ] The matrix judges macOS cells by the memory the budget covers (ADR 0030 and the owner's rule: the budget covers the engine's memory), with the reason in ADR 0030; or the excess is fixed.
- [ ] The matrix report job is green or each red cell names its issue.

**Depends on** {{#m2-19-allocator-policy}}
