---
title: The CLI and Python share one copy of their common pieces, and the CLI records when a write finished after it finished
milestone: F1 · Foundations
labels: type:feature, area:cli, P1, risk:low, size:S
---
**Goal.** The command line and Python use one copy of what both need, and the provenance a file records is true.

**Context.** F0's close ({{#f0-11-close}}) found one copy each, in the CLI and in Python, of `now_ns`, the job id, the "made" document and the call text; the two interfaces share no formatters; Python's `top` re-implements the kernels' top-k on a heap the ledger does not count. And a bug: the CLI sets `Provenance.finished` before the write runs.

**Acceptance criteria**
- [ ] `Provenance.finished` is taken after the write; a test checks it is not before the last byte's write.
- [ ] One copy of each shared piece, in the engine, used by both; Python's `top` uses the kernels' top-k under the ledger.
