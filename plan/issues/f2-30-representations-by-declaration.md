---
title: A derived representation is one declaration, as an operation is
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P0, risk:medium, size:M
---
**Goal.** Adding a derived representation (oriented lists, a quotient graph, the flat index — ADR 0032) is one declaration, with no edit in the planner's cost, supplies or session code.

**Context.** The planner's design review (`docs/research/planner-review-2026-12/review.md` § 3.2): "no code per operation" holds, "no code per representation" does not. `Cost` (`planner/cost.rs`) has fields `raw`, `inn` and `projection` and a list `builds: Vec<Build>`; `represent.rs` already has one `Builder` per kept representation. What is left: the three per-representation `Holder` fields, `supplies`, the `uses` closure in `planner::plan` (`planner/mod.rs`) and `Session::drop_for`, which name each one. CLAUDE.md: if adding something needs more than its declaration, the design has a defect.

**Design.** Representations declare their holders per stage (with {{#f1-07-planner-v2}}'s staged holders), what they are built from and whether a session keeps them; the planner iterates over the declarations.

**Acceptance criteria**
- [x] The four representations of today are declarations; `Cost` has no field per representation. — done: PR #929 (`represent::DERIVED`; `Cost::held`; `tools/baseline.sh` byte-identical before and after)
- [ ] A test adds a toy representation with no planner edit.
- [ ] An entry can declare a derived representation that the session keeps and a second call reuses (moved from {{#f2-39-one-declaration-per-operation}}, which keeps its use by triangles' forward lists).
- [ ] With boxes 2 and 3: the raw tier's exclusion is one rule (`run::compute`'s build loop filters as `Cost::of` does, or a toy test covers a raw-tier plan); `run::compute`'s in-file source and `Read::Beside`'s counts take the representation's own, not the in-lists'; `execute`'s doc says a plan of another session fails with `no raw copy`; `cost.rs`' and `run/mod.rs`' two comments say what the code does (the review of PR #929)
- [ ] `Read::Beside` counts the representation's own lists, not the in-lists', and the comments of `cost.rs` say what the code does (the planner's side of box 4) (PR #938)

**Depends on** {{#f1-07-planner-v2}}
