---
title: A text input says what it holds: int64 identifiers on request, why a column is text, and SNAP's direction
milestone: F2 · Engine on every machine
labels: type:feature, area:ingest, P2, risk:low, size:S
---
**Goal.** A text file whose first negative identifier comes late still builds as `int64`, and the machine-readable plan carries the reason an identifier column is read as text.

**Context.** {{#m2-33-signed-integer-ids}} (PR #630) detects `int64` identifiers from the first 100 lines. It left:
- A negative value that first appears after the 100-line sample, in a column whose first lines are all non-negative, is an invalid row, and the ingest refuses with a clear message. `ids=` accepts only `auto` and `string`, so the user cannot ask for `int64`.
- The JSON `detected.ids` has no note field: only the text summary says why a column that mixes negative values and values above 2^63 − 1 is text.
- The `ids` provenance parameter says `"integer"` for signed columns too.

**Design.** `ids="int64"` (and `"uint64"`) as explicit values, checked against the column. The refusal for a late negative value names that option. `detected.ids` gets a `note` field with the summary's reason. The provenance parameter names the type. `design/DECISIONS.md` records the names.

**Acceptance criteria**
- [ ] A file whose first negative identifier comes after the sample builds with `ids="int64"`, and without it the refusal names the option
- [ ] `detected.ids.note` holds the reason; the JSON schema of the plan lists it
- [ ] The provenance of a signed build names `int64`
- [ ] A SNAP text file's `# Directed graph` comment sets the direction the user did not give, or the plan says it was ignored (dogfood of the F1 close)

**Depends on** nothing.
