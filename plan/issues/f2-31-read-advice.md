---
title: Advice on mapped files that does what the plan says
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P1, risk:low, size:S
---
**Goal.** When the engine advises the operating system to read a mapped file ahead, the bytes are resident when the plan says so, and the plan never claims a warm-up that did not happen.

**Context**
- One `MADV_WILLNEED` call reads at most `max(io_pages, ra_pages)` (128 KiB on this host's NVMe, Linux 6.12 `mm/readahead.c`): on a cold 64 MiB file one call left 131,072 bytes resident; 128 KiB pieces made all of it resident (#264's check). The planner advises `WillNeed` on whole ranges, and the plan prints "warmed ahead" (`crates/everygraph-engine/src/planner/document.rs`, `AccessHint::WillNeed`; the snapshot in `crates/everygraph-engine/tests/planner/`).
- The design review of the planner (`docs/research/planner-review-2026-12/review.md` § 2.5) found this to be I/O-layer work, not planning, and moved it out of {{#f1-07-planner-v2}}.

**Design**
1. **Now:** the plan stops saying "warmed ahead". It names the advice it gives, not a result it does not check.
2. `WillNeed` in pieces no larger than the device's read-ahead, or `MADV_POPULATE_READ` where the kernel has it, chosen by an interleaved A/B of the cold first pass on orkut and Friendster. The plan says the data is read ahead only when that is true.

**Acceptance criteria**
- [ ] No plan text or document says "warmed ahead" for a single `WillNeed` call over a range larger than the device's read-ahead. The words are approved visible text (`design/preview/explain.md`, `docs/ux-contract.md`, the golden transcripts `crates/everygraph-cli/tests/golden/{terminal,piped}.md`, `crates/everygraph-host/tests/all/explain.rs`; from `planner/document.rs`, `AccessHint::WillNeed`), so the new words need a preview and a row in `design/DECISIONS.md` first (CLAUDE.md § 8).
- [ ] The A/B of the advice in the pull request (exploratory): time and bytes read of the cold first pass, interleaved, on orkut and Friendster.
- [ ] A cold first pass under the chosen advice has the bytes resident that the plan says (a counting test with `mincore` or `cachestat` on a small file).

**Depends on** {{#f1-25-cli-python-shared-pieces}}
