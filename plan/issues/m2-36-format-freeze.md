---
title: Freeze the .eg format for 0.1: every byte-level decision taken, a compatibility corpus in CI
milestone: F1 · Foundations
labels: type:spec, area:format, P0, risk:medium, size:M
---
**Goal.** Release 0.1 promises that the files it writes stay readable. Before that promise, every open decision about `.eg` bytes is taken and written into `docs/spec/`, each specification states the version it freezes, and a corpus of files written by the release candidate is opened by every later reader in CI.

**Context**
- After the freeze, a change to `.eg` bytes costs a format version and a reader for the old one (`docs/spec/eg-container.md` § 10).
- Open decisions that change bytes (audit `issues.md` § 3 item 4; REPORT § 6.10; `docs/research/review-2026-12/plan-diff.md` row #273):
  - chunked hub records ({{#m1-17-chunked-hub-records}});
  - the dictionary key type of signed integers ({{#m2-33-signed-integer-ids}});
  - the graph statistics section ({{#f1-05-graph-stats}});
  - the result model and its stored key, with u64-capable result id columns ({{#f1-02-result-model}}); the run's facts, with the plan and its adaptations, stored beside the key (same issue);
  - the identity of a file as a chain over batches (R1), stable edge ids across merges (R3), no id reuse (R4), results that name their inputs (R8): text decisions of the review (r9, `docs/research/review-2026-12/r9-dynamic/synthesis.md`), written into `docs/spec/eg-container.md` with the review; the code comes with segments ({{#m9-04-temporal-segments}});
  - the index layout of large graphs: {{#m2-32-large-sections}} builds the index in pieces in bounded memory and writes today's layout, so the freeze records that layout as it is.
- Whether 1.x readers meet u64 result ids is stated here (REPORT § 6.10).
- Not in scope: a new compact codec. A codec value that 0.1 readers refuse can be added later without breaking the promise ({{#m1-16-codec-0124}}).

**Design.** A checklist in `docs/spec/eg-container.md` § 10 (or a new § "Frozen in 1.0"): each item above with its decision and the issue that took it. Each specification that describes `.eg` bytes states the format version it freezes and which fields a later minor version may still use. A small corpus of `.eg` files written by the release candidate (undirected, directed, weighted, with events, with a stored result, with statistics) is kept as test data.

**Acceptance criteria**
- [ ] Each decision above is written into `docs/spec/`, with the issue or ADR that took it
- [ ] Each `.eg` specification states "frozen" with its version and the fields reserved for minor versions
- [ ] The corpus is committed; CI opens every file with `verify --deep` on every reader build, including wasm32
- [ ] No open issue proposes a change to the bytes that 0.1 writes (`rg` over `plan/issues` for the specifications' names, each hit answered in the pull request)
- [ ] {{#m8-08-release}} depends on this issue

**Depends on** {{#m1-17-chunked-hub-records}}, {{#m2-33-signed-integer-ids}}, {{#f1-05-graph-stats}}, {{#f1-02-result-model}}
