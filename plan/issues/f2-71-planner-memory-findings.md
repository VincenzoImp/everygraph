---
title: The planner memory lane's crates hold no open finding that F2's exit needs
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P1, risk:low, size:M
---
**Goal.** One place for the findings on the crates of the Planner memory lane (`docs/ROADMAP.md`, "F2's lanes") that F2's exit needs (`CLAUDE.md` § 2): a lane on these crates takes the ready boxes here into its next block. A bug goes to the issue it concerns first; when it lands here, this issue carries the label `correctness` while it holds it.

**Crates.** The engine's `planner` lock and `everygraph-host`.

**Acceptance criteria**
None yet: each box is a finding that a lane or a review files here.
- [ ] The freed blocks that the page backend keeps, and the written bytes not yet on the drive, can take the room of a call's reserve beyond the process's 16 MiB (its threads' part and its terms of page tables and index): a root counts as held only what is reserved (`Budget::give_back_kept`: held and kept within the limit), and the reserve part of a claim is never reserved. So the ledger and the kept blocks can reach the budget less 16 MiB while the kernel holds the page tables and the index of a mapped cold file beside them (read from the code and arithmetic: up to 52 MB on com-friendster at its smallest budget on the map; not reproduced). Either the root holds a call's reserve beyond the process's part while its grant lives (core `Budget`, the planner's `admit`), or a cgroup test shows that what stays kept at a run's peak is within the process's part. A correctness finding (PR #948's lane) (PR #948)
- [ ] A kept result whose node column is stored as `uint64` holds the wide and the narrow column together while it is read (`run::stored`, 12 bytes a node), and its plan counts the narrow one (`kept result`, 4 bytes a node): the read is then refused after admission. No writer of this version writes one (read from the code, PR #948's lane) (PR #948)

**Depends on** nothing.
