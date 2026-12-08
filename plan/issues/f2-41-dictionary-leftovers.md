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
- The 600-key case and its property test over key lengths and sample sparsity: moved to {{#f1-39-ingest-holds-what-it-plans}} (2026-12-06)
- [ ] The counting-allocator test of a dictionary covers `verify --deep` and `renumber` within its slack
- [ ] The spilled-runs list is reserved; a test with many spills shows it
- [ ] ADR 0008 states the prefix index as built
- [ ] `ingest` plans with the ids kind it builds with: the command line sets the kind only when it builds, Python when it plans (PR #804)
- [ ] An ingest admitted by its plan is not refused at a checkpoint (friendster at 4 GB: refused after 2 min 24 s, needs 4.4 GB; orkut at 300 MB: 327 MB); until then a refusal keeps the phases a rerun can reuse (C-8, R-3) instead of deleting the 32 GB plain copy (dogfood of the F1 close)

**Depends on** {{#f2-12-dictionary-untracked-heap}}
