---
title: The identifier dictionary tells a failed input read from a failed scratch read
milestone: F2 · Engine on every machine
labels: type:feature, area:ingest, P2, risk:low, size:S
---
**Goal.** When ingest fails while it builds the identifier dictionary, the error says whether the input or the scratch space failed, as the rest of ingest does.

**Context.** {{#f1-10-defects}} (PR #555) sent every scratch read of the build to `BuildError::Scratch`. Inside `crates/everygraph-ingest/src/ids/`, `DictionaryError::Read` still holds both kinds of read, so a user whose scratch disk fails is told that the input could not be read.

**Design.** Split the variant by the file that was read; map the scratch one to `BuildError::Scratch`. No new error kind visible to the user beyond the two that exist.

**Acceptance criteria**
- Merged into {{#f2-52-ingest-buffers-reserved}} on 2026-12-08 (same files, `ids/`): a fault-injection test fails each dictionary read in turn: an input read gives the input error, a scratch read gives `BuildError::Scratch`, and the store is left clean.

**Depends on** {{#f1-10-defects}}, {{#f0-07-ingest-ids}} (this fix applies to whichever mapping ships)
