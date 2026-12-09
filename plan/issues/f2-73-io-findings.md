---
title: The io lane's crates hold no open finding that F2's exit needs
milestone: F2 · Engine on every machine
labels: type:feature, area:foundations, P1, risk:low, size:M, correctness
---
**Goal.** One place for the findings on the crates of the io lane (`docs/ROADMAP.md`, "F2's lanes") that F2's exit needs (`CLAUDE.md` § 2): a lane on these crates takes the ready boxes here into its next block. A bug goes to the issue it concerns first; when it lands here, this issue carries the label `correctness` while it holds it.

**Crates.** `everygraph-io`.

**Acceptance criteria**
- [ ] `container::a_second_writer_is_refused_while_the_first_lives_and_not_after_kill_9` (everygraph-io) failed once in the merge gate of PR #939 (a documents-only batch, 2026-12-09 23:35, the holder assertion after the refusal): the refusal said "another process is writing" while `/proc/locks` then listed the file by its own device and inode, so the holder lookup at refusal time missed a lock it should name, or the test reads a later state; the message names the holder whenever `/proc/locks` lists it, shown by a 1,000-run loop clean

**Depends on** nothing.
