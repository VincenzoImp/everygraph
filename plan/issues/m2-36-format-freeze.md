---
title: Freeze the .eg format for 0.1: every byte-level decision taken, a compatibility corpus in CI
milestone: F5 · Packages and v0.1 launch
labels: type:spec, area:format, P0, risk:medium, size:M, later
---
**Goal.** Release 0.1 promises that the files it writes stay readable. The freeze is the act that makes that promise: every `.eg` byte decision, taken in F1, is checked as written into `docs/spec/`, each specification states the version it freezes, and a corpus of files written by the release candidate is opened by every later reader in CI. The act is in F5, once the product ingest that writes the format is measured ({{#f2-06-ingest-product}}) and the release candidate exists; the decisions stay in F1.

**Context**
- After the freeze, a change to `.eg` bytes costs a format version and a reader for the old one (`docs/spec/eg-container.md` § 10).
- Open decisions that change bytes (audit `issues.md` § 3 item 4; REPORT § 6.10; `02ef002c:docs/research/review-2026-12/plan-diff.md` (git history) row #273):
  - chunked hub records: decided, no-go for version 1 ({{#m1-17-chunked-hub-records}}; `docs/spec/eg-adjacency.md` § 4);
  - the dictionary key type of signed integers ({{#m2-33-signed-integer-ids}});
  - the graph statistics section ({{#f1-05-graph-stats}});
  - the graph identity as a logical digest computed at build, with column digests carried by lineage inputs, and the stored form of results as Arrow columns with a descriptor and a null rule ({{#f1-15-eg-identity-and-results}}, {{#f1-02-result-model}}). Every result of the registry is stored in that form; kind 10 (EGRES) holds only the results with parts of `docs/spec/eg-communities.md` (the hierarchy, the map) and the results written before the stored form, which readers list and never serve. The freeze decides whether results with parts move to columns, and removes kind 10 if they do; and it decides the cost of a small result: a one-row `u64` result takes 24,576 bytes of file today (its record, and its Arrow, layout and statistics sections, each padded to a 4 KiB page, with the table of contents; review of #550). Two choices shrink it: whether a section shorter than a page needs page alignment (a container rule), and whether a column under a page uses Arrow's 64-byte alignment instead of 4096 (`eg-columns.md` § 3);
  - the result model and its stored key, with u64-capable result id columns ({{#f1-02-result-model}}); the run's facts, with the plan and its adaptations, stored beside the key (same issue);
  - the identity of a file as a chain over batches (R1), stable edge ids across merges (R3), no id reuse (R4), results that name their inputs (R8): text decisions of the review (r9, `docs/research/review-2026-12/r9-dynamic/synthesis.md`), written into `docs/spec/eg-container.md` with the review; the code comes with segments ({{#m9-04-temporal-segments}});
  - what the planner reads and records (design review of the planner, `docs/research/planner-review-2026-12/review.md` § 2.8): `.stats` holds the longest in-list and the in-data bytes, which ingest writes ({{#f1-07-planner-v2}}, slice 4); a kept result's record can carry declared and measured bytes per holder and the measured counts (levels, communities, quotient entries per level) ({{#f1-02-result-model}}); the plan and refusal schema (public at 0.1) has the final holder shape `{least, most, elastic}` with no closed `kind` enum, and a refusal's `when` (`docs/ux-contract.md` § 3.6, § 6.1, P-22);
  - the index layout of large graphs: {{#m2-32-large-sections}} builds the index in pieces in bounded memory and writes today's layout, so the freeze records that layout as it is.
- Whether 1.x readers meet u64 result ids is stated here (REPORT § 6.10).
- Not in scope: a new compact codec. A codec value that 0.1 readers refuse can be added later without breaking the promise ({{#m1-16-codec-0124}}).

**Design.** A checklist in `docs/spec/eg-container.md` § 10 (or a new § "Frozen in 1.0"): each item above with its decision and the issue that took it. Each specification that describes `.eg` bytes states the format version it freezes and which fields a later minor version may still use. A small corpus of `.eg` files written by the release candidate (undirected, directed, weighted, with events, with a stored result, with statistics) is kept as test data.

**Acceptance criteria**
- [ ] Each decision above is written into `docs/spec/`, with the issue or ADR that took it
- [ ] Files written by the pre-release ({{#f2-98-pre-release}}) are refused by the frozen reader with the message that pre-release decided (a test)
- [ ] Each `.eg` specification states "frozen" with its version and the fields reserved for minor versions
- [ ] The corpus is committed; CI opens every file with `verify --deep` on every reader build, including wasm32
- [ ] No open issue proposes a change to the bytes that 0.1 writes (`rg` over `plan/issues` for the specifications' names, each hit answered in the pull request)
- [ ] {{#m8-08-release}} depends on this issue
- [ ] The stored form of results with parts is fixed: the hierarchy and the map of `eg-communities.md` keep typed values (kind 10) until this freeze (ADR 0033, Consequences); this issue decides whether they move to columns, writes the form into `eg-container.md` § 6 and `eg-communities.md`, and amends ADR 0033 (2026-12-06)
- [ ] The codec rule is in `docs/spec/eg-container.md`: a codec is a pure function of the section's input (no sampling by a random number, no clock, no thread count), so the same input gives the same bytes (`docs/research/sota-ingest-query.md` C10); a test encodes each codec's sections twice, at 1 and 16 threads, with the same bytes (2026-12-06)
- [ ] The result columns' edge cases have tests (left by the second review of PR #550): bit reads at start offsets 2 and 6 mod 8; an engine test that a type or nullability mismatch on a matched key is an error; a descriptor named `schema.column.` with no column name is reported as damage, not listed as unknown

**Depends on** {{#f2-26-architecture-review}}, {{#m1-17-chunked-hub-records}}, {{#m2-33-signed-integer-ids}}, {{#f1-05-graph-stats}}, {{#f1-02-result-model}}, {{#f1-15-eg-identity-and-results}}, {{#f2-06-ingest-product}}, {{#f2-98-pre-release}}
