---
title: The registry's declaration scales to the catalog: constructors, open needs, honest bounds, validated parameters
milestone: F1 · Foundations
labels: type:feature, area:engine, P0, risk:medium, size:L
---
**Goal.** Adding any algorithm of the catalog (REPORT § 9.6) is one short declaration and its kernel, with no boilerplate and no change to common types.

**Context.** The Fable design review of {{#f1-01-engine-registry}} (PR #539) kept the core shape (a static `Entry` beside the kernel, per-crate `operations()`, `Call`/`Args` checked once, per-entry versions, holders checked against `Budget::peak`, builders with counted work) and named what does not scale yet:
- Entries run 98–236 lines, mostly struct literals; `components` holds WCC and SCC behind one flag, with branches in `needs`, `work` and `run`.
- `Needs`/`Lanes`/`Rep` are closed around today's five operations (`projection_degrees: Option<&str>` is one operation's field; `Rep` lives in the engine, so an algorithm crate cannot name one); there is no lane for a caller-chosen edge property (SSSP, MST and matching need one; `weights: bool` means event counts).
- `Bound::Spillable` is overloaded: it carries zero bytes, the planner only checks that one exists and gives no estimate, and it covers "not counted yet" (Leiden), "structure-dependent, in memory" (SCC pairs in a `Stable` entry) and the ADR's meaning. `Work` has no per-worker term; `Work.passes` and `access` are one value per call, where ADR 0032 promises per-pass detail for {{#f1-07-planner-v2}}.
- `Param` has no range or validation, no signed, 64-bit or string types, no category; `Call::parameters` keys a seed set by its length, so two seed sets share a key.
- Smaller: `Sheet.class`, `exact`, `order_free` and `stability` have no reader outside tests; `Args` getters panic on a misspelled name at run time; `list()` turns a broken entry into an empty column list; `step` duplicates `passes`.

**Design.** As DataFusion's `ScalarUDF` builders and Neo4j GDS's procedure descriptors: `const fn` constructors with defaults for `Param`, `Holder`, `Sheet` and `Schema`; output bytes derived from the schema; one entry per algorithm (split WCC and SCC); `Rep` beside `Entry` and `Needs` as a set of reps read with `lanes.get(rep)`, plus an edge-property lane; `Bound::Unknown` replaces `Sheet.exempt` and is refused for `stable`; a true `Spillable` declares a minimum, a most and scratch bytes; a per-worker term in `Work`; per-pass work; `Param` with type, range and category, validated by the registry before `run`; parameter keys hash the values. Delete fields that nothing reads, or give them their reader.

**Acceptance criteria**
- [x] Leftovers of the review of #539: a forced `Regime::Streamed` with no forced tier and a kept raw copy does not pick Raw (today plan() refuses with RAW_STREAMED); the SCC check uses a budget peak that leaves its pairs' purpose out (today the subtraction is only a lower bound and can miss an overrun while the pairs are freed), and names `scc::PAIRS`; the builders' test is exhaustive over `Rep` (a const assertion or a match).
- [x] PageRank's and WCC's entries are each a fraction of today's lines (recorded, not a target), and a new toy algorithm with an edge-property parameter needs one entry and its kernel only (test).
- [x] WCC and SCC are separate entries; same result hashes as before (determinism grid, oracle).
- [x] `Bound::Unknown` is refused for a `stable` entry (test); `Spillable` entries plan with their minimum and scratch bytes.
- [x] Two calls with different seed sets of the same length get different keys (test); an invalid parameter is refused before `run` with a message naming the range (test).
- [x] No `Sheet` field without a non-test reader; `Args` misspellings fail at check time, not run time.

**Depends on** {{#f1-01-engine-registry}}
