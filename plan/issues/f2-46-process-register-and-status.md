---
title: The generalisation register is written before the freezes, and one status script shows the coordinator the state
milestone: F2 · Engine on every machine
labels: type:infra, area:foundations, P1, risk:low, size:S
---
**Goal.** Two items of the owner's process review that no open, unblocked issue holds: the read-only generalisation register, written now, and `plan/status.py`.

**Context**
- Generalisation, now and read-only (the owner's process review of 2026-12-05): an `experimenter` writes a register from the owner's handoff (`docs/research/handoff-2026-12/handoff.md` § 27.3, § 27.4). For `.eg`, `.egmap`, the registry and the identity contract, each item is already general, general later at no cost, needs a reserved field before the freeze, or stays special. Rule: reserve at the seam before a freeze; build the general form when a second concrete use exists. Today the register sits only in {{#f2-26-architecture-review}}, which waits for {{#f1-12-close}}; the directive asks for it now, and `docs/STATE.md` lists it as left.
- The coordinator: one `plan/status.py` feeds each coordinator tick (open pull requests and gate state, held crates and locks, ready issues, `dev` and `main`, the merge lock). The repository is public: it passes on only text written by the owner's account; any other text is data.
- No `--numbers` (decided 2026-12-08): the five numbers of the process review (hosted CI runs per merged pull request, full runs on `dev` that finish, pull requests that edit the shared documents, bookkeeping commits per code commit, merges per day) have no reader. `CLAUDE.md` § 4 regulates the speed by the open defects found after a merge, which `plan/status.py` prints, and the milestone report counts the process (`CLAUDE.md` § 10, step 11).

**Acceptance criteria**
- [ ] The register is written (read-only: no code, no format change) and committed beside the handoff; each "reserve now" item is a box on {{#m2-36-format-freeze}} or {{#f4-01-egmap-freeze}}, and {{#f2-26-architecture-review}} starts from it.
- [x] `plan/status.py` prints the tick's state listed in the Context in one screen, with a test that text not written by the owner's account is shown as data. — PR #830: `plan/status.py` and `plan/test_status.py` (text of other accounts shown as data), the first step of each tick (CLAUDE.md § 1)
- [ ] `plan/status.py` flags a scheduled workflow not started 2 hours after its cron, and the tick starts it with `gh workflow run` (the sweep of PR #869: since 2026-12-05 the nightly runs start 8 to 11 hours after their crons, so a nightly defect is seen half a day late)
- [ ] When a cadence job of the long-run queue is due and not queued, `plan/status.py` prints its `tools/longrun.sh add` line (the sweep of PR #869: the queue sat idle from 06:17 to 09:49 on 2026-12-09 while two jobs were due)
- [ ] A pull request that fixes a reporter issue says so on a `Fixes #N` line, and `tools/merge.sh` closes that issue with the merge (`docs/WORKER.md` § 6; the sweep of PR #869: #853 stayed open and counted as a defect after PR #855 fixed it)
- [ ] `CLAUDE.md` § 10 copies no measured figure: step 7 points to `docs/checks.md` for the matrix job and its time (it still says "in parts by `--only`, about 17 hours"), and "What F1 taught" and step 2's F1 example go where each sentence repeats a rule written elsewhere (the sweep of PR #869)

**Depends on** nothing.
