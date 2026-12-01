---
title: A derived representation is one declaration, as an operation is
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P1, risk:medium, size:M
---
**Goal.** Adding a derived representation (oriented lists, a quotient graph, the flat index — ADR 0032) is one declaration, with no edit in the planner's cost, supplies or session code.

**Context.** The planner's design review (`docs/research/planner-review-2026-12/review.md` § 3.2): "no code per operation" holds, "no code per representation" does not. `Cost` has fields `raw`, `inn`, `projection` and `building`; `supplies`, `uses` and `Session::drop_for` name each one, so a fourth representation needs edits in five places. CLAUDE.md: if adding something needs more than its declaration, the design has a defect.

**Design.** Representations declare their holders per stage (with {{#f1-07-planner-v2}}'s staged holders), what they are built from and whether a session keeps them; the planner iterates over the declarations.

**Acceptance criteria**
- [ ] The four representations of today are declarations; `Cost` has no field per representation.
- [ ] A test adds a toy representation with no planner edit.

**Depends on** {{#f1-07-planner-v2}}
