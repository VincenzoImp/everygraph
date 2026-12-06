---
title: A dictionary build that fits is never refused, and its last buffers are reserved
milestone: F2 · Engine on every machine
labels: type:feature, area:ingest, P1, risk:medium, size:M
---
**Goal.** The identifier dictionary admits every build its plan says fits, and no buffer of its build, verification or renumbering is outside the ledger.

**Context.** {{#f2-12-dictionary-untracked-heap}} (PR #690) left:
- Phase B guesses a unit's memory as `sampled × 1024 × (100 + 2 · average key)`. With long keys and a sparse sample the guess can pass the budget, and `in_rounds` refuses the first task of a build that would fit: 600 keys of up to 64 KiB at 64 MiB asked for 130 MB (the test runs that case at 256 MiB).
- Per-thread key buffers of at most 64 KiB in `Dictionary::verify` (used by `verify --deep`) and in `renumber` for the slot layout with variable-width keys.
- The list of spilled runs is not reserved: about 100 to 250 bytes per spill, so it grows with the input over the budget.
- ADR 0008's line on the prefix index's key buffer no longer holds.

**Design.** Cap the first task's guess at what is available, and measure the unit from the first task's real use; reserve the per-thread key buffers with the call's holders; reserve the spilled-runs list as it grows; amend ADR 0008.

**Acceptance criteria**
- [ ] The 600-key case runs at the smallest budget its plan names (64 MiB or less), and a property test over key lengths and sample sparsity finds no build refused at a budget its plan accepts
- [ ] The counting-allocator test of a dictionary covers `verify --deep` and `renumber` within its slack
- [ ] The spilled-runs list is reserved; a test with many spills shows it
- [ ] ADR 0008 states the prefix index as built

**Depends on** {{#f2-12-dictionary-untracked-heap}}
