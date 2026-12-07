---
title: A byte size never rounds up into the next unit's digits
milestone: F1 · Foundations
labels: type:feature, area:engine, P1, risk:low, size:S
---
**Goal.** Sizes print as the contract says at every boundary: 999.6 MB is not `1000 MB`, and 99.96 MB is not `100.0 MB`.

**Context.** Found while building {{#f1-34-explain}} (PR #673): the three copies of `size()` (engine, command line, Python) round after choosing the unit, so a value just below a unit boundary prints with one digit too many. The same plan also showed a plan decided after counting choose its regime on a peak above the budget, so its reason reads "the state leaves 0 B of it".

The command line's `wrap` (`render.rs`) can also split a figure from its unit ("3.5" at the end of a line, "GB" on the next) in a refusal (PR #673's fix round).

**Design.** One `size()` (the engine's; the command line and Python call it), rounding before the unit is chosen. The regime of a plan decided after counting is chosen on what the run holds until its checkpoint, or its reason is not printed until it is counted.

**Acceptance criteria**
- [x] One `size()`; a property test over every boundary of every unit (`x.95`, `x99.95`, `999.95`) checks the digits and the unit (PR #777: `sizes_keep_the_contract_at_every_boundary`)
- [x] A plan decided after counting prints no reason that says the state leaves 0 B (PR #777: checked in `checkpoints.rs`)
- [x] `wrap` never breaks a line between a figure and its unit (PR #777: `words()`/`is_unit` in `wrap` and `wrap_clauses`)
- [x] `rough_count` never rounds into the next unit's digits either (999,960 prints `1000k`), and `rough_size`'s whole numbers from 10 up (`612 MB`) are checked against the contract's two significant digits (PR #733) (PR #777: `rough_counts_never_round_…`, `sizes_never_round_…`; the contract now says three significant digits)
- [x] The engine's own `size` (`planner/document.rs`, used by `planner/build.rs` and `planner/measured.rs`) is the host's algorithm, one function for every surface (PR #733 fixed the host's)

**Depends on** {{#f1-34-explain}}, {{#f1-25-cli-python-shared-pieces}}
